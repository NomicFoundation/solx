//!
//! The `emit` event statement.
//!

use slang_solidity_v2::ast::ArgumentsDeclaration;
use slang_solidity_v2::ast::Definition;
use slang_solidity_v2::ast::EmitStatement;
use slang_solidity_v2::ast::Expression;

use solx_mlir::Value;

use crate::scope::function::FunctionScope;

impl<'contract, 'source_unit, 'context> FunctionScope<'contract, 'source_unit, 'context> {
    /// The `emit` event statement. The indexed arguments are evaluated from the last to the first, a
    /// reference-typed one hashed into its topic where it is evaluated, and the others follow in
    /// order, encoded where the event is emitted.
    pub fn emit_statement(&mut self, node: &EmitStatement) {
        let Some(Definition::Event(event)) = node.event().resolve_to_definition() else {
            unreachable!("emit target resolves to an event definition");
        };
        let parameters: Vec<_> = event.parameters().iter().collect();
        let arguments: Vec<Expression> = match node.arguments() {
            ArgumentsDeclaration::PositionalArguments(positional) => positional.iter().collect(),
            ArgumentsDeclaration::NamedArguments(named) => Self::named_arguments(
                &named,
                parameters.iter().map(|parameter| parameter.node_id()),
            ),
        };
        let mut indexed = Vec::new();
        for (parameter, argument) in parameters.iter().zip(&arguments).rev() {
            if parameter.is_indexed() {
                let parameter_type = self.typing(parameter.get_type());
                indexed.push(if parameter_type.is_scalar() {
                    self.converted(argument, parameter_type)
                } else {
                    Value::keccak256(self.expression(argument), self)
                });
            }
        }
        indexed.reverse();
        let (non_indexed_arguments, non_indexed_types): (Vec<_>, Vec<_>) = parameters
            .iter()
            .zip(arguments)
            .filter(|(parameter, _)| !parameter.is_indexed())
            .map(|(parameter, argument)| (argument, self.typing(parameter.get_type())))
            .unzip();
        let non_indexed = self.external_arguments(&non_indexed_arguments, &non_indexed_types);

        let signature = (!event.is_anonymous()).then(|| {
            event
                .compute_canonical_signature()
                .expect("canonical signature is computable for a named event")
        });
        self.current_block()
            .emit(signature.as_deref(), &indexed, &non_indexed, self);
    }
}
