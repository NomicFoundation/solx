//!
//! The argument lists of call-shaped constructs, emitted in definition parameter order.
//!

use std::collections::HashMap;

use slang_solidity_v2::ast::ArgumentsDeclaration;
use slang_solidity_v2::ast::Expression;
use slang_solidity_v2::ast::NamedArguments;
use slang_solidity_v2::ast::NodeId;
use slang_solidity_v2::ast::Parameter;
use slang_solidity_v2::ast::Parameters;

use solx_mlir::Type as MlirType;
use solx_mlir::Value;

use crate::scope::function::FunctionScope;

impl<'contract, 'source_unit, 'context> FunctionScope<'contract, 'source_unit, 'context> {
    /// Emits each argument in the definition's parameter order, converted to and paired with its
    /// parameter.
    pub fn arguments_declaration(
        &mut self,
        arguments: &ArgumentsDeclaration,
        parameters: &Parameters,
    ) -> Vec<(Parameter, Value<'context>)> {
        parameters
            .iter()
            .zip(Self::ordered_arguments(arguments, parameters))
            .map(|(parameter, argument)| {
                let parameter_type = self.typing(parameter.get_type());
                let value = self.converted(&argument, parameter_type);
                (parameter, value)
            })
            .collect()
    }

    /// Emits each argument in the custom error's parameter order as `external_arguments` does, so a
    /// reference argument is encoded when the error reverts.
    pub fn error_arguments(
        &mut self,
        arguments: &ArgumentsDeclaration,
        parameters: &Parameters,
    ) -> Vec<Value<'context>> {
        let ordered: Vec<Expression> = match arguments {
            ArgumentsDeclaration::PositionalArguments(positional) => positional.iter().collect(),
            ArgumentsDeclaration::NamedArguments(named) => Self::named_arguments(
                named,
                parameters.iter().map(|parameter| parameter.node_id()),
            ),
        };
        let parameter_types: Vec<_> = parameters
            .iter()
            .map(|parameter| self.typing(parameter.get_type()))
            .collect();
        self.external_arguments(&ordered, &parameter_types)
    }

    /// The positional argument list of a call, each argument evaluated in order.
    pub fn positional_arguments(&mut self, arguments: &[Expression]) -> Vec<Value<'context>> {
        arguments
            .iter()
            .map(|argument| self.expression(argument))
            .collect()
    }

    /// A call's arguments, each converted to the parameter type it is passed as.
    pub fn converted_arguments(
        &mut self,
        arguments: &[Expression],
        parameters: &[MlirType<'context>],
    ) -> Vec<Value<'context>> {
        arguments
            .iter()
            .zip(parameters)
            .map(|(argument, &parameter_type)| self.converted(argument, parameter_type))
            .collect()
    }

    /// The arguments of an external dispatch, which the callee ABI-decodes from the call data
    /// rather than reading in place: a reference-typed argument is encoded out of the data location
    /// it already lives in, so only a scalar converts to its parameter type.
    pub fn external_arguments(
        &mut self,
        arguments: &[Expression],
        parameters: &[MlirType<'context>],
    ) -> Vec<Value<'context>> {
        arguments
            .iter()
            .zip(parameters)
            .map(|(argument, &parameter_type)| {
                if parameter_type.is_scalar() {
                    self.converted(argument, parameter_type)
                } else {
                    self.expression(argument)
                }
            })
            .collect()
    }

    /// The arguments of a call-shaped construct in its definition's parameter order.
    pub fn ordered_arguments(
        arguments: &ArgumentsDeclaration,
        parameters: &Parameters,
    ) -> Vec<Expression> {
        match arguments {
            ArgumentsDeclaration::PositionalArguments(positional) => positional.iter().collect(),
            ArgumentsDeclaration::NamedArguments(named) => Self::named_arguments(
                named,
                parameters.iter().map(|parameter| parameter.node_id()),
            ),
        }
    }

    /// The named argument list of a call, reordered into the targets' declaration order through
    /// the label bindings slang resolves.
    pub fn named_arguments(
        named: &NamedArguments,
        targets: impl Iterator<Item = NodeId>,
    ) -> Vec<Expression> {
        let mut by_target: HashMap<NodeId, Expression> = named
            .iter()
            .map(|argument| {
                (
                    argument
                        .name()
                        .resolve_to_definition()
                        .expect("slang binds every named-argument label")
                        .node_id(),
                    argument.value(),
                )
            })
            .collect();
        targets
            .map(|target| {
                by_target
                    .remove(&target)
                    .expect("slang validates every parameter receives a named argument")
            })
            .collect()
    }
}
