//!
//! Arithmetic expressions: the additive, multiplicative, and exponentiation operators, and the
//! `addmod`/`mulmod` modular built-ins.
//!

use slang_solidity_v2::ast::AdditiveExpression;
use slang_solidity_v2::ast::AdditiveExpressionOperator;
use slang_solidity_v2::ast::ExponentiationExpression;
use slang_solidity_v2::ast::Expression;
use slang_solidity_v2::ast::MultiplicativeExpression;
use slang_solidity_v2::ast::MultiplicativeExpressionOperator;
use slang_solidity_v2::ast::UserDefinedOperatorExpression;

use solx_mlir::Context;
use solx_mlir::Type as MlirType;
use solx_mlir::Value;

use crate::scope::function::FunctionScope;

impl<'contract, 'source_unit, 'context> FunctionScope<'contract, 'source_unit, 'context> {
    /// `a + b` and `a - b`, both operands converted to the binder's result type.
    pub fn additive(&mut self, node: &AdditiveExpression) -> Value<'context> {
        if let Some(function) = node.resolve_operator_to_function() {
            return self.bound_operator(&function, &[node.left_operand(), node.right_operand()]);
        }
        let (lhs, rhs) =
            self.converted_operands(node.get_type(), &node.left_operand(), &node.right_operand());
        match node.operator() {
            AdditiveExpressionOperator::Plus(_) => lhs.add(rhs, self.checked, self),
            AdditiveExpressionOperator::Minus(_) => lhs.subtract(rhs, self.checked, self),
        }
    }

    /// `a * b`, `a / b`, and `a % b`, both operands converted to the binder's result type.
    pub fn multiplicative(&mut self, node: &MultiplicativeExpression) -> Value<'context> {
        if let Some(function) = node.resolve_operator_to_function() {
            return self.bound_operator(&function, &[node.left_operand(), node.right_operand()]);
        }
        let (lhs, rhs) =
            self.converted_operands(node.get_type(), &node.left_operand(), &node.right_operand());
        match node.operator() {
            MultiplicativeExpressionOperator::Asterisk(_) => lhs.multiply(rhs, self.checked, self),
            MultiplicativeExpressionOperator::Slash(_) => lhs.divide(rhs, self.checked, self),
            MultiplicativeExpressionOperator::Percent(_) => lhs.remainder(rhs, self),
        }
    }

    /// `a ** b`, the base converted to the binder's result type and the exponent kept at its own type.
    pub fn exponentiation(&mut self, node: &ExponentiationExpression) -> Value<'context> {
        let result_type = self.typing(node.get_type());
        let exponent = self.expression(&node.right_operand());
        let base = self.converted(&node.left_operand(), result_type);
        base.exponentiate(exponent, self.checked, self)
    }

    /// The shared `addmod`/`mulmod` lowering: the three operands widened to the word width the
    /// built-in works at rather than their own narrower types, evaluated right to left with the
    /// modulus checked for zero before the other two, then combined by `operator`.
    pub fn modular(
        &mut self,
        arguments: &[Expression],
        operator: impl FnOnce(
            Value<'context>,
            Value<'context>,
            Value<'context>,
            &Context<'context>,
        ) -> Value<'context>,
    ) -> Value<'context> {
        let word = MlirType::word(self.melior);
        let modulus = self.converted(&arguments[2], word).divisor_check(self);
        let right = self.converted(&arguments[1], word);
        let left = self.converted(&arguments[0], word);
        operator(left, right, modulus, self)
    }
}
