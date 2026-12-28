//!
//! Function definition emission to Sol dialect MLIR.
//!

pub mod assembly;
pub mod expression;
pub mod statement;

use slang_solidity_v2::ast::ArgumentsDeclaration;
use slang_solidity_v2::ast::Definition;
use slang_solidity_v2::ast::FunctionDefinition;
use slang_solidity_v2::ast::FunctionKind;
use slang_solidity_v2::ast::ModifierDefinition;
use slang_solidity_v2::ast::ModifierInvocations;
use slang_solidity_v2::ast::VirtualTarget;

use solx_mlir::Function;
use solx_mlir::FunctionDispatch;
use solx_mlir::FunctionKind as MlirFunctionKind;
use solx_mlir::FunctionOrigin;
use solx_mlir::Place;
use solx_mlir::StateMutability;
use solx_mlir::Value;
use solx_standard_json::output::source::debug_symbols::function::Function as DebugSymbolsFunction;

use crate::contract::object::Object;
use crate::contract::segment::Segment;
use crate::scope::contract::ContractScope;
use crate::scope::function::FunctionScope;
use crate::scope::source_unit::SourceUnitScope;

impl<'source_unit, 'context> ContractScope<'source_unit, 'context> {
    /// Defines `function`'s `sol.func` in the contract body at its first naming, binding parameters
    /// and named-return pointers into a fresh function frame.
    ///
    /// The `sol.func` carries the definition's location, and the implicit return of a body that
    /// falls through carries the closing brace's.
    pub fn function_definition(&mut self, function: &FunctionDefinition) -> Function<'context> {
        if !self.defined_functions.insert(function.node_id()) {
            return self.source_unit.function_signature(function);
        }

        let is_constructor = matches!(function.kind(), FunctionKind::Constructor);
        let is_most_derived_constructor = is_constructor
            && matches!(self.object, Object::Contract(contract) if contract
                .constructor()
                .is_some_and(|constructor| constructor.node_id() == function.node_id()));
        let body = function
            .body()
            .expect("slang admits a call naming a function declaration nothing implements");
        let selector = match self.segment {
            Segment::Deploy { .. } => None,
            Segment::Runtime { .. } => match (self.object, function.enclosing_definition()) {
                (Object::Contract(contract), Some(Definition::Contract(_)))
                    if matches!(contract.resolve_virtual(function), Some(VirtualTarget::Function(resolved))
                        if resolved.node_id() == function.node_id()) =>
                {
                    function.compute_selector()
                }
                (Object::Library(library), Some(Definition::Library(enclosing)))
                    if library.node_id() == enclosing.node_id() =>
                {
                    function.compute_selector()
                }
                _ => None,
            },
        };

        let mut signature = self.source_unit.function_signature(function);
        if is_constructor {
            signature
                .function_type
                .parameters
                .extend(self.segment.constructor().parameter_types());
        }

        // Only the most derived constructor is the object's creation entry point; the chain calls
        // every base constructor.
        let dispatch = match function.kind() {
            FunctionKind::Constructor if is_most_derived_constructor => {
                FunctionDispatch::Kind(MlirFunctionKind::Constructor)
            }
            FunctionKind::Constructor => FunctionDispatch::Symbol,
            FunctionKind::Fallback => FunctionDispatch::Kind(MlirFunctionKind::Fallback),
            FunctionKind::Receive => FunctionDispatch::Kind(MlirFunctionKind::Receive),
            FunctionKind::Regular => {
                FunctionDispatch::Identifier(self.function_identifier(function))
            }
        };

        let name = DebugSymbolsFunction::source_name(function);
        self.at_node(function, |scope| {
            let entry = signature.define(
                name.as_str(),
                selector,
                dispatch,
                FunctionOrigin::Declared,
                StateMutability::from(function.attributes().mutability()),
                scope,
                scope.contract.body,
            );

            if is_constructor {
                let constructor = scope.segment.constructor();
                constructor.bind_parameters(function, entry);
            }

            scope.function(entry, &signature, |scope| {
                for (index, parameter) in function.parameters().iter().enumerate() {
                    let Some(identifier) = parameter.name() else {
                        continue;
                    };
                    scope.at_node(&parameter, |scope| {
                        scope.define_local(
                            identifier.name(),
                            signature.function_type.parameters[index],
                            |_scope| entry.argument(index),
                        );
                    });
                }

                scope.return_pointers = function
                    .returns()
                    .map(|returns| {
                        returns
                            .iter()
                            .enumerate()
                            .map(|(index, parameter)| {
                                let return_type = scope.return_types[index];
                                scope.at_node(&parameter, |scope| match parameter.name() {
                                    Some(identifier) => scope.define_local(
                                        identifier.name(),
                                        return_type,
                                        |scope| Value::default_initialized(return_type, scope),
                                    ),
                                    None => Place::stack_default(return_type, scope),
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                if is_most_derived_constructor {
                    scope.base_constructor_arguments();
                }
                if is_constructor {
                    scope.base_constructor_call();
                }
                scope.modifier_invocations(&function.attributes().modifier_invocations());

                scope.statements(&body.statements());

                if !scope.current_block().is_terminated() {
                    scope.at_node_end(&body, |scope| {
                        let values: Vec<_> = scope
                            .return_types
                            .iter()
                            .zip(&scope.return_pointers)
                            .map(|(&return_type, pointer)| pointer.load(return_type, scope))
                            .collect();
                        scope.current_block().r#return(&values, scope);
                    });
                }
            });
        });
        signature
    }

    /// Defines a modifier's `sol.modifier` in the contract body at its first naming, binding its
    /// parameters into a fresh frame. `sol-inline-modifiers` later expands its `sol.placeholder`.
    pub fn modifier_definition(&mut self, modifier: &ModifierDefinition) -> Function<'context> {
        if !self.defined_functions.insert(modifier.node_id()) {
            return self.source_unit.modifier_signature(modifier);
        }

        let body = modifier
            .body()
            .expect("slang admits an invocation of a modifier nothing implements");
        let signature = self.source_unit.modifier_signature(modifier);
        let name = modifier.name().name().to_owned();
        self.at_node(modifier, |scope| {
            let entry = signature.define(
                name.as_str(),
                None,
                FunctionDispatch::Modifier,
                FunctionOrigin::Declared,
                StateMutability::NonPayable,
                scope,
                scope.contract.body,
            );

            scope.function(entry, &signature, |scope| {
                for (index, parameter) in modifier.parameters().iter().enumerate() {
                    let Some(identifier) = parameter.name() else {
                        continue;
                    };
                    scope.at_node(&parameter, |scope| {
                        scope.define_local(
                            identifier.name(),
                            signature.function_type.parameters[index],
                            |_scope| entry.argument(index),
                        );
                    });
                }

                scope.statements(&body.statements());

                if !scope.current_block().is_terminated() {
                    scope.at_node_end(&body, |scope| {
                        scope.current_block().r#return(&[], scope);
                    });
                }
            });
        });
        signature
    }
}

impl<'contract, 'source_unit, 'context> FunctionScope<'contract, 'source_unit, 'context> {
    /// Emits the modifier invocations in source order, each a `sol.modifier_invocation` whose
    /// region evaluates the arguments and yields them, ahead of the body. `sol-inline-modifiers`
    /// later expands each modifier's `sol.placeholder` into the next modifier, and the last
    /// one's into this function's body. An entry naming a base is a base-constructor call,
    /// which the constructor chain consumes. The `sol.return_vars` ahead of the invocations
    /// names the return pointers, and the function returns what they hold, so a modifier
    /// argument assigning a return variable sets the result even when the body does not run.
    pub fn modifier_invocations(&mut self, node: &ModifierInvocations) {
        let mut return_pointers = Some(self.return_pointers.clone());
        for invocation in node.iter() {
            let Some(definition) = self.contract.invoked_modifier(&invocation) else {
                continue;
            };
            if let Some(pointers) = return_pointers.take() {
                self.at_node(node, |scope| {
                    scope.current_block().return_variables(&pointers, scope);
                });
            }
            let modifier = self.contract.modifier_definition(&definition);
            self.at_node(&invocation, |scope| {
                let arguments_block = scope.current_block().modifier_invocation(&modifier, scope);
                scope.region(arguments_block, |scope| {
                    if let Some(arguments) = invocation.arguments() {
                        let values: Vec<_> = scope
                            .arguments_declaration(
                                &ArgumentsDeclaration::PositionalArguments(arguments),
                                &definition.parameters(),
                            )
                            .into_iter()
                            .map(|(_, value)| value)
                            .collect();
                        scope.current_block().r#yield(&values, scope);
                    }
                });
            });
        }
    }
}

impl<'context> SourceUnitScope<'context> {
    /// The name a constructor has in the source, its keyword, which a synthesized constructor
    /// takes too.
    pub const CONSTRUCTOR_KEYWORD: &'static str = "constructor";

    /// The name of the function running the state variable initializers, which no source names.
    pub const INITIALIZER_NAME: &'static str = "initializer";

    /// The function's symbol: its internal signature qualified by the node id, since internal
    /// signatures alone collide.
    pub fn function_symbol(function: &FunctionDefinition) -> String {
        format!(
            "{}_{}",
            function
                .compute_internal_signature()
                .expect("every emitted function has an internal signature"),
            function.node_id(),
        )
    }

    /// The modifier's symbol: its internal signature qualified by the node id, as bases may declare
    /// modifiers of the same name.
    pub fn modifier_symbol(modifier: &ModifierDefinition) -> String {
        format!(
            "{}_{}",
            modifier
                .compute_internal_signature()
                .expect("every emitted modifier has an internal signature"),
            modifier.node_id(),
        )
    }
}
