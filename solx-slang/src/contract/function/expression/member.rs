//!
//! Member access expressions: struct fields and the environment intrinsics.
//!

use num::BigInt;
use slang_solidity_v2::ast::BuiltIn;
use slang_solidity_v2::ast::CallMode;
use slang_solidity_v2::ast::ContractDefinition;
use slang_solidity_v2::ast::Definition;
use slang_solidity_v2::ast::Expression;
use slang_solidity_v2::ast::Identifier;
use slang_solidity_v2::ast::MemberAccessExpression;
use slang_solidity_v2::ast::Type;
use slang_solidity_v2::ast::TypeName;

use solx_mlir::Place;
use solx_mlir::Type as MlirType;
use solx_mlir::Value;

use crate::contract::function::expression::call::external_callee::ExternalCallee;
use crate::contract::object::Object;
use crate::scope::function::FunctionScope;

impl<'contract, 'source_unit, 'context> FunctionScope<'contract, 'source_unit, 'context> {
    /// A struct field loads from its place; an enum member is its ordinal; a `super` member is the
    /// internal pointer of the override the object runs after the enclosing contract; a qualified
    /// member resolves as the name it qualifies, a function among them by its declaration; an
    /// externally visible function reached through a contract instance or `this` is the pointer
    /// dispatching it, and one reached through its library the pointer at the library's linked
    /// address; every other member access is an environment or EVM intrinsic.
    pub fn member_access(&mut self, node: &MemberAccessExpression<'context>) -> Value<'context> {
        let operand = node.operand();

        if matches!(
            node.member().resolve_to_definition(),
            Some(Definition::StructMember(_))
        ) {
            let (place, element_type) = self.member_access_place(node);
            return place.load(element_type, self);
        }

        if let Some(Definition::EnumMember(member)) = node.member().resolve_to_definition() {
            self.expression_effect(&operand);
            let Some(Definition::Enum(enum_definition)) = member.enclosing_definition() else {
                unreachable!("an enum member is declared by an enum");
            };
            let ordinal = enum_definition
                .members()
                .iter()
                .position(|candidate| candidate.node_id() == member.node_id())
                .expect("an enum lists the members it declares");
            let enum_type = self.typing(node.get_type());
            return Value::constant_from_bigint(&BigInt::from(ordinal), enum_type, self);
        }

        if let Some(enclosing_contract) = Self::super_contract(&operand)
            && let Some(Definition::Function(function)) = node.member().resolve_to_definition()
        {
            let function = self.contract.super_function(&function, &enclosing_contract);
            return self.contract.pointer_constant(&function);
        }

        if Self::is_qualified_member(&operand, &node.member()) {
            let Some(Definition::Function(function)) = node.member().resolve_to_definition() else {
                return self.identifier(&node.member());
            };
            return self.contract.pointer_constant(&function);
        }

        if let Some(Type::Function(function_type)) = node.get_type() {
            match function_type.call_mode() {
                CallMode::External => {
                    let Some(callee) = function_type
                        .associated_definition()
                        .and_then(ExternalCallee::from_definition)
                    else {
                        unreachable!("an external function type names the callee it dispatches");
                    };
                    let address = self.converted(&operand, MlirType::address(self.melior, false));
                    return Value::external_function_constant(
                        address,
                        callee.selector(),
                        self.typing(node.get_type()),
                        self,
                    );
                }
                CallMode::Delegate { bound: false } => {
                    let Some(Definition::Function(function)) =
                        function_type.associated_definition()
                    else {
                        unreachable!("a library member names the function it delegates to");
                    };
                    let selector = function
                        .compute_selector()
                        .expect("slang delegate-calls only an externally visible function");
                    let address = self.library_address(&function);
                    return Value::external_function_constant(
                        address,
                        selector,
                        self.typing(node.get_type()),
                        self,
                    );
                }
                _ => {}
            }
        }

        match node.member().resolve_to_built_in() {
            Some(BuiltIn::AddressBalance) => {
                let address = self.converted(&operand, MlirType::address(self.melior, false));
                Value::balance(address, self)
            }
            Some(BuiltIn::AddressCodehash) => {
                let address = self.converted(&operand, MlirType::address(self.melior, false));
                Value::code_hash(address, self)
            }
            Some(BuiltIn::AddressCode) => {
                let address = self.converted(&operand, MlirType::address(self.melior, false));
                Value::code(address, self)
            }
            Some(BuiltIn::Length) => {
                if let Expression::MemberAccessExpression(code) = operand.unwrap_singleton_tuple()
                    && code.member().resolve_to_built_in() == Some(BuiltIn::AddressCode)
                {
                    let address =
                        self.converted(&code.operand(), MlirType::address(self.melior, false));
                    return Value::code_size(address, self);
                }
                self.expression(&operand).length(self)
            }
            Some(BuiltIn::ByteArrayLength) => {
                let Some(Type::ByteArray(byte_array_type)) = operand.get_type() else {
                    unreachable!("slang resolves `ByteArrayLength` on a fixed bytes operand alone");
                };
                self.expression_effect(&operand);
                Value::constant_from_bigint(
                    &BigInt::from(byte_array_type.width()),
                    self.typing(node.get_type()),
                    self,
                )
            }
            Some(BuiltIn::FunctionSelector) => self.external_selector(&operand),
            Some(BuiltIn::FunctionAddress) => {
                self.expression(&operand).external_function_address(self)
            }
            Some(BuiltIn::TxOrigin) => Value::tx_origin(self),
            Some(BuiltIn::TxGasPrice) => Value::tx_gas_price(self),
            Some(BuiltIn::MsgSender) => Value::msg_sender(self),
            Some(BuiltIn::MsgValue) => Value::msg_value(self),
            Some(BuiltIn::MsgSig) => Value::msg_sig(self),
            Some(BuiltIn::MsgData) => Value::msg_data(self),
            Some(BuiltIn::BlockTimestamp) => Value::block_timestamp(self),
            Some(BuiltIn::BlockNumber) => Value::block_number(self),
            Some(BuiltIn::BlockCoinbase) => Value::block_coinbase(self),
            Some(BuiltIn::BlockChainid) => Value::block_chain_id(self),
            Some(BuiltIn::BlockBasefee) => Value::block_base_fee(self),
            Some(BuiltIn::BlockGaslimit) => Value::block_gas_limit(self),
            Some(BuiltIn::BlockBlobbasefee) => Value::block_blob_base_fee(self),
            Some(BuiltIn::BlockDifficulty) => Value::block_difficulty(self),
            Some(BuiltIn::BlockPrevrandao) => Value::block_prev_randao(self),
            Some(BuiltIn::TypeEnumMin) => Value::zero(self.typing(node.get_type()), self),
            Some(BuiltIn::TypeEnumMax) => {
                let enum_type = self.typing(node.get_type());
                Value::constant_from_bigint(&BigInt::from(enum_type.enum_max()), enum_type, self)
            }
            Some(BuiltIn::TypeMin) => Value::minimum(self.typing(node.get_type()), self),
            Some(BuiltIn::TypeMax) => Value::maximum(self.typing(node.get_type()), self),
            Some(BuiltIn::TypeName) => {
                let name = match Self::meta_type_definition(&operand) {
                    Definition::Contract(contract) => contract.name(),
                    Definition::Interface(interface) => interface.name(),
                    Definition::Library(library) => library.name(),
                    _ => unreachable!("slang resolves `.name` on a code-bearing type alone"),
                };
                Value::string_literal(name.name().as_bytes(), self)
            }
            Some(BuiltIn::TypeInterfaceId) => {
                let interface_id = match Self::meta_type_definition(&operand) {
                    Definition::Interface(interface) => interface.compute_interface_id(),
                    Definition::Contract(contract) => contract.compute_interface_id(),
                    _ => unreachable!(
                        "slang resolves `.interfaceId` on an interface or an abstract contract alone"
                    ),
                };
                Value::selector(
                    interface_id.expect("an interface or an abstract contract has an identifier"),
                    self.typing(node.get_type()),
                    self,
                )
            }
            Some(BuiltIn::TypeCreationCode) => {
                Value::object_code(Self::meta_object_identifier(&operand).as_str(), self)
            }
            Some(BuiltIn::TypeRuntimeCode) => Value::object_code(
                solx_utils::Dependencies::runtime_identifier(
                    Self::meta_object_identifier(&operand).as_str(),
                )
                .as_str(),
                self,
            ),
            Some(BuiltIn::ErrorSelector) => {
                let Some(Definition::Error(error)) = Self::resolved_definition(&operand) else {
                    unreachable!("`.selector` on an error names an error definition");
                };
                Value::selector(
                    error.compute_selector().expect("an error has a selector"),
                    self.typing(node.get_type()),
                    self,
                )
            }
            Some(BuiltIn::EventSelector) => {
                let Some(Definition::Event(event)) = Self::resolved_definition(&operand) else {
                    unreachable!("`.selector` on an event names an event definition");
                };
                Value::left_aligned_bytes(
                    event
                        .compute_topic0()
                        .expect("an event has a topic")
                        .to_vec(),
                    MlirType::fixed_bytes(self.melior, solx_utils::BYTE_LENGTH_FIELD),
                    self,
                )
            }
            _ => unimplemented!("unsupported member access: {}", node.member().name()),
        }
    }

    /// The address yielded by `s.field` together with the field's element MLIR type. A
    /// contract-qualified state variable (`C.x`) is the variable's own place.
    pub fn member_access_place(
        &mut self,
        node: &MemberAccessExpression<'context>,
    ) -> (Place<'context>, MlirType<'context>) {
        let base = node.operand();
        if Self::is_qualified_member(&base, &node.member()) {
            return self.identifier_place(&node.member());
        }
        let Some(Type::Struct(struct_type)) = base.get_type() else {
            unreachable!("a member-access place always has a struct base");
        };
        let Definition::Struct(struct_definition) = struct_type.definition() else {
            unreachable!("slang StructType always references a Struct definition");
        };

        let Some(Definition::StructMember(member)) = node.member().resolve_to_definition() else {
            unreachable!("a struct field access binds to the member it names");
        };
        let field_index = struct_definition
            .members()
            .iter()
            .position(|candidate| candidate.node_id() == member.node_id())
            .expect("a struct lists the members it declares");

        let base_value = self.expression(&base);
        let element_type = base_value.r#type().element_type(field_index as u64);
        (
            Place::from(base_value).gep_field(field_index, element_type, self),
            element_type,
        )
    }

    /// The ABI selector `.selector` yields: an operand naming a function or a public state
    /// variable folds to its selector constant, while a pointer value carries its own.
    pub fn external_selector(&mut self, operand: &Expression<'context>) -> Value<'context> {
        let operand = &operand.unwrap_singleton_tuple();
        if let Expression::MemberAccessExpression(access) = operand
            && let Some(callee) = access
                .member()
                .resolve_to_definition()
                .and_then(ExternalCallee::from_definition)
        {
            self.expression_effect(&access.operand());
            return Value::selector(callee.selector(), MlirType::selector(self.melior), self);
        }
        if let Expression::Identifier(identifier) = operand
            && let Some(Definition::Function(function)) = identifier.resolve_to_definition()
            && let Some(selector) = function.compute_selector()
        {
            return Value::selector(selector, MlirType::selector(self.melior), self);
        }
        self.expression(operand).external_function_selector(self)
    }

    /// The contract a `super` operand resolves after: the one the keyword is written in.
    pub fn super_contract<'unit>(operand: &Expression<'unit>) -> Option<ContractDefinition<'unit>> {
        match operand.unwrap_singleton_tuple() {
            Expression::SuperKeyword(keyword) => Some(
                keyword
                    .enclosing_contract()
                    .expect("slang resolves `super` in the contract it is written in"),
            ),
            _ => None,
        }
    }

    /// Whether the member access qualifies a scope and so resolves through its member: a
    /// contract, a library, or an alias chain of any depth. A selector-bearing library function
    /// is dispatched as an external callee instead.
    fn is_qualified_member(operand: &Expression, member: &Identifier) -> bool {
        match Self::resolved_definition(operand) {
            Some(Definition::Contract(_) | Definition::Import(_)) => true,
            Some(Definition::Library(_)) => match member.resolve_to_definition() {
                Some(Definition::Constant(_) | Definition::StateVariable(_)) => true,
                Some(Definition::Function(function)) => function.compute_selector().is_none(),
                _ => false,
            },
            _ => false,
        }
    }

    /// The object identifier of the contract or library `type(X)` names.
    fn meta_object_identifier(operand: &Expression) -> String {
        let Some(object) = Object::from_definition(Self::meta_type_definition(operand)) else {
            unreachable!("slang resolves the code built-ins on a deployable object alone")
        };
        object.identifier()
    }

    /// The definition `type(X)` names.
    fn meta_type_definition<'unit>(operand: &Expression<'unit>) -> Definition<'unit> {
        let Expression::TypeExpression(type_expression) = operand.unwrap_singleton_tuple() else {
            unreachable!("the type built-ins decorate a `type(..)` expression");
        };
        let TypeName::IdentifierPath(path) = type_expression.type_name() else {
            unreachable!("`type(..)` of a contract, interface, or library names it by path");
        };
        path.resolve_to_definition()
            .expect("slang resolves the type `type(..)` names")
    }
}
