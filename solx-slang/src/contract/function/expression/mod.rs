//!
//! Expression lowering to MLIR SSA values, routed to each expression kind's lowering.
//!

pub mod arithmetic;
pub mod array;
pub mod assignment;
pub mod bitwise;
pub mod call;
pub mod comparison;
pub mod conditional;
pub mod identifier;
pub mod index_access;
pub mod keyword;
pub mod literal;
pub mod logical;
pub mod member;
pub mod tuple;
pub mod unary;

use slang_solidity_v2::ast::BuiltIn;
use slang_solidity_v2::ast::Definition;
use slang_solidity_v2::ast::Expression;
use slang_solidity_v2::ast::Number;
use slang_solidity_v2::ast::Type;

use solx_mlir::Place;
use solx_mlir::Type as MlirType;
use solx_mlir::Value;

use crate::contract::function::expression::call::options::Options;
use crate::scope::function::FunctionScope;

use self::call::Call;

impl<'contract, 'source_unit, 'context> FunctionScope<'contract, 'source_unit, 'context> {
    /// Lowers an expression to its single MLIR value, routing each kind to its lowering. An
    /// expression the binder folded to an integer constant materializes it directly.
    pub fn expression(&mut self, node: &Expression) -> Value<'context> {
        self.at_node(node, |scope| {
            let slang_type = node.get_type();
            if let Some(Type::Literal(literal_type)) = &slang_type
                && let Some(Number::Integer(value)) = Number::from_literal_kind(literal_type.kind())
            {
                return Value::constant_from_bigint(&value, scope.typing(slang_type), scope);
            }
            match node {
                Expression::TrueKeyword(_) => scope.boolean_literal(true),
                Expression::FalseKeyword(_) => scope.boolean_literal(false),
                Expression::StringExpression(inner) => scope.string_literal(inner),
                Expression::Identifier(inner) => scope.identifier(inner),
                Expression::ThisKeyword(_) => scope.this_value(),
                Expression::AdditiveExpression(inner) => scope.additive(inner),
                Expression::MultiplicativeExpression(inner) => scope.multiplicative(inner),
                Expression::ExponentiationExpression(inner) => scope.exponentiation(inner),
                Expression::BitwiseAndExpression(inner) => scope.bitwise_and(inner),
                Expression::BitwiseOrExpression(inner) => scope.bitwise_or(inner),
                Expression::BitwiseXorExpression(inner) => scope.bitwise_xor(inner),
                Expression::ShiftExpression(inner) => scope.shift(inner),
                Expression::EqualityExpression(inner) => scope.equality(inner),
                Expression::InequalityExpression(inner) => scope.inequality(inner),
                Expression::AndExpression(inner) => scope.and(inner),
                Expression::OrExpression(inner) => scope.or(inner),
                Expression::PrefixExpression(inner) => scope
                    .prefix(inner)
                    .expect("a prefix expression in value position yields a value"),
                Expression::PostfixExpression(inner) => scope.postfix(inner),
                Expression::AssignmentExpression(inner) => scope
                    .assignment(inner)
                    .expect("an assignment in value position yields its assigned value"),
                Expression::ConditionalExpression(inner) => scope.conditional(inner),
                Expression::TupleExpression(inner) => scope.tuple(inner),
                Expression::ArrayExpression(inner) => scope.array(inner),
                Expression::MemberAccessExpression(inner) => scope.member_access(inner),
                Expression::IndexAccessExpression(inner) => scope.index_access(inner),
                Expression::FunctionCallExpression(_) => scope
                    .expression_values(node)
                    .into_iter()
                    .next()
                    .expect("a call in value position yields a value"),
                Expression::DecimalNumberExpression(_) => {
                    unreachable!("the binder folds every decimal literal to an integer constant")
                }
                Expression::HexNumberExpression(inner) => scope.hex_number_literal(inner),
                Expression::CallOptionsExpression(inner) => {
                    let function = scope.expression(&inner.operand());
                    Options::new(Some(&inner.options()), scope);
                    function
                }
                Expression::NewExpression(_) => {
                    unreachable!("`new C` denotes a creation function, which only a call consumes")
                }
                Expression::TypeExpression(_) => {
                    unimplemented!("`type(..)` expressions are not yet supported")
                }
                Expression::ElementaryType(_)
                | Expression::PayableKeyword(_)
                | Expression::SuperKeyword(_) => {
                    unimplemented!("a type or `super`/`payable` keyword is not a value expression")
                }
            }
        })
    }

    /// Lowers an expression that occupies a multi-value position: a tuple yields its elements, a
    /// call its result list, and any other expression its single value.
    pub fn expression_values(&mut self, node: &Expression) -> Vec<Value<'context>> {
        match node {
            Expression::TupleExpression(inner) => self.tuple_values(inner),
            Expression::FunctionCallExpression(inner)
                if matches!(
                    Call::callee(inner).0,
                    Expression::MemberAccessExpression(access)
                        if access.member().resolve_to_built_in() == Some(BuiltIn::ArrayPush)
                ) =>
            {
                self.at_node(node, |scope| {
                    let (place, element_type) = scope.function_call_place(inner);
                    vec![place.load(element_type, scope)]
                })
            }
            Expression::FunctionCallExpression(inner) => {
                self.at_node(node, |scope| Call::emit(inner, scope))
            }
            Expression::ConditionalExpression(inner) => {
                self.at_node(node, |scope| scope.conditional_values(inner))
            }
            _ => vec![self.expression(node)],
        }
    }

    /// Resolves an assignable expression, its parentheses peeled, to the place it denotes together
    /// with its element MLIR type, serving both the read path and the assignment lvalue path. A
    /// parenthesized place is a single-element tuple, peeled here; a multi-element tuple denotes
    /// several places, resolved by `expression_places`.
    pub fn expression_place(&mut self, node: &Expression) -> (Place<'context>, MlirType<'context>) {
        let node = &node.unwrap_singleton_tuple();
        match node {
            Expression::Identifier(inner) => self.identifier_place(inner),
            Expression::MemberAccessExpression(inner) => {
                self.at_node(node, |scope| scope.member_access_place(inner))
            }
            Expression::IndexAccessExpression(inner) => {
                self.at_node(node, |scope| scope.index_access_place(inner))
            }
            Expression::FunctionCallExpression(inner) => {
                self.at_node(node, |scope| scope.function_call_place(inner))
            }
            _ => unimplemented!(
                "expression is not an assignable place: {:?}",
                std::mem::discriminant(node)
            ),
        }
    }

    /// Resolves an expression in multi-place position: a tuple yields its elements' places, nested
    /// and parenthesized tuples flattening in and a blank element denoting none; any other
    /// expression its single place. The place-side sibling of `expression_values`.
    pub fn expression_places(
        &mut self,
        node: &Expression,
    ) -> Vec<Option<(Place<'context>, MlirType<'context>)>> {
        match node {
            Expression::TupleExpression(inner) => self.tuple_places(inner),
            _ => vec![Some(self.expression_place(node))],
        }
    }

    /// The types of the places `expression_places` resolves, without resolving them, a blank
    /// element denoting none.
    pub fn expression_types(&mut self, node: &Expression) -> Vec<Option<MlirType<'context>>> {
        match node {
            Expression::TupleExpression(inner) => inner
                .items()
                .iter()
                .flat_map(|item| match item.expression() {
                    Some(element) => self.expression_types(&element),
                    None => vec![None],
                })
                .collect(),
            _ => vec![Some(self.typing(node.get_type()))],
        }
    }

    /// Emits an expression for its side effects, discarding the values. `new C;` denotes a creation
    /// function rather than performing one, so it evaluates nothing, as does a builtin or a type,
    /// while an uncalled builtin or function member evaluates only its operand; a modifier's `_;`
    /// is the placeholder the modified body expands at.
    pub fn expression_effect(&mut self, node: &Expression) {
        match node {
            Expression::FunctionCallExpression(call) => {
                self.at_node(node, |scope| Call::emit(call, scope));
            }
            Expression::CallOptionsExpression(inner) => self.at_node(node, |scope| {
                scope.expression_effect(&inner.operand());
                Options::new(Some(&inner.options()), scope);
            }),
            Expression::PrefixExpression(inner) => {
                self.at_node(node, |scope| scope.prefix(inner));
            }
            Expression::AssignmentExpression(inner) => {
                self.at_node(node, |scope| scope.assignment(inner));
            }
            Expression::ConditionalExpression(inner) => {
                self.at_node(node, |scope| scope.conditional_effect(inner));
            }
            Expression::TupleExpression(inner) => self.tuple_effect(inner),
            Expression::NewExpression(_) => {}
            Expression::ThisKeyword(_) | Expression::SuperKeyword(_) => {}
            Expression::Identifier(inner)
                if matches!(
                    inner.resolve_to_built_in(),
                    Some(BuiltIn::ModifierUnderscore)
                ) =>
            {
                self.at_node(node, |scope| scope.current_block().placeholder(scope));
            }
            Expression::Identifier(inner) if inner.resolve_to_built_in().is_some() => {}
            Expression::Identifier(inner)
                if matches!(
                    inner.resolve_to_definition(),
                    Some(
                        Definition::Contract(_)
                            | Definition::Interface(_)
                            | Definition::Library(_)
                            | Definition::Import(_)
                            | Definition::Struct(_)
                            | Definition::Enum(_)
                            | Definition::Error(_)
                            | Definition::Event(_)
                            | Definition::UserDefinedValueType(_)
                    )
                ) => {}
            Expression::MemberAccessExpression(inner)
                if matches!(
                    Self::resolved_definition(&inner.operand()),
                    Some(
                        Definition::Contract(_)
                            | Definition::Interface(_)
                            | Definition::Library(_)
                            | Definition::Import(_)
                    )
                ) => {}
            Expression::MemberAccessExpression(inner)
                if matches!(
                    inner.member().resolve_to_built_in(),
                    Some(
                        BuiltIn::AbiDecode
                            | BuiltIn::AbiEncode
                            | BuiltIn::AbiEncodeCall
                            | BuiltIn::AbiEncodePacked
                            | BuiltIn::AbiEncodeWithSelector
                            | BuiltIn::AbiEncodeWithSignature
                            | BuiltIn::AddressCall
                            | BuiltIn::AddressDelegatecall
                            | BuiltIn::AddressSend
                            | BuiltIn::AddressStaticcall
                            | BuiltIn::AddressTransfer
                            | BuiltIn::ArrayPop
                            | BuiltIn::ArrayPush
                            | BuiltIn::BytesConcat
                            | BuiltIn::StringConcat
                            | BuiltIn::Wrap
                            | BuiltIn::Unwrap
                    )
                ) =>
            {
                self.expression_effect(&inner.operand());
            }
            Expression::MemberAccessExpression(inner)
                if matches!(
                    inner.member().resolve_to_definition(),
                    Some(Definition::Function(_))
                ) =>
            {
                self.expression_effect(&inner.operand());
            }
            Expression::ElementaryType(_) | Expression::TypeExpression(_) => {}
            Expression::IndexAccessExpression(inner)
                if matches!(inner.get_type(), Some(Type::MetaType(_))) => {}
            _ => {
                self.expression(node);
            }
        }
    }

    /// Emits an expression and converts its value to `target_type`, be it an implicit reconciliation
    /// to the binder's type or an explicit `T(x)` cast. A string literal reaching a bytes-like target
    /// folds to that constant directly, since a materialized `sol.string_lit` value cannot be
    /// reinterpreted.
    pub fn converted(
        &mut self,
        expression: &Expression,
        target_type: MlirType<'context>,
    ) -> Value<'context> {
        if let Expression::StringExpression(literal) = expression.unwrap_singleton_tuple()
            && target_type.is_bytes_like()
        {
            return Value::left_aligned_bytes(literal.value(), target_type, self);
        }
        self.expression(expression).convert(target_type, self)
    }

    /// Evaluates both operands right-first for legacy compatibility, converts them to the binder's
    /// common type as `cleaned` does, and returns them in source order.
    pub fn converted_operands(
        &mut self,
        slang_type: Option<Type>,
        left: &Expression,
        right: &Expression,
    ) -> (Value<'context>, Value<'context>) {
        let result_type = self.typing(slang_type);
        let right = self.cleaned(right, result_type);
        let left = self.cleaned(left, result_type);
        (left, right)
    }

    /// Lowers a multi-value expression to its values at their own types, each paired with the
    /// expression it comes from, a nested tuple flattening into the same list as `tuple_values`. A
    /// string literal is left for `converted_evaluated` to emit at its conversion, so it is allocated
    /// after the values converted before it, as legacy does.
    pub fn evaluated_values(
        &mut self,
        node: &Expression,
    ) -> Vec<(Expression, Option<Value<'context>>)> {
        match node {
            Expression::TupleExpression(tuple) => {
                let mut values = Vec::new();
                for item in tuple.items().iter() {
                    let element = item.expression().expect("slang validates tuple elements");
                    values.extend(self.evaluated_values(&element));
                }
                values
            }
            Expression::FunctionCallExpression(_) | Expression::ConditionalExpression(_) => self
                .expression_values(node)
                .into_iter()
                .map(|value| (node.clone(), Some(value)))
                .collect(),
            _ if let Expression::StringExpression(_) = node.unwrap_singleton_tuple() => {
                vec![(node.clone(), None)]
            }
            _ => vec![(node.clone(), Some(self.expression(node)))],
        }
    }

    /// Converts a value from `evaluated_values` to `target_type`, emitting a string literal it left
    /// as `converted` does.
    pub fn converted_evaluated(
        &mut self,
        (expression, value): (Expression, Option<Value<'context>>),
        target_type: MlirType<'context>,
    ) -> Value<'context> {
        match value {
            Some(value) => value.convert(target_type, self),
            None => self.converted(&expression, target_type),
        }
    }

    /// Emits an expression converted to `target_type` as `converted` does, an enum range-checked
    /// even at its own type, for the operands of a comparison, the elements of an array literal,
    /// the receiver of an attached call and an indexed event argument.
    pub fn cleaned(
        &mut self,
        expression: &Expression,
        target_type: MlirType<'context>,
    ) -> Value<'context> {
        let value = self.converted(expression, target_type);
        if target_type.is_enum() {
            return value.enum_cast(target_type, self);
        }
        value
    }

    /// The definition a bare (`E`) or namespace-qualified (`Lib.E`) name resolves to.
    pub fn resolved_definition(expression: &Expression) -> Option<Definition> {
        match expression.unwrap_singleton_tuple() {
            Expression::Identifier(identifier) => identifier.resolve_to_definition(),
            Expression::MemberAccessExpression(access) => access.member().resolve_to_definition(),
            _ => None,
        }
    }
}
