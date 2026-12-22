//!
//! State variable emission: the place a declaration resolves to and the inline initializers, run
//! ahead of the constructor.
//!

use slang_solidity_v2::ast::Expression;
use slang_solidity_v2::ast::StateVariableDefinition;
use slang_solidity_v2::ast::StateVariableMutability;

use solx_mlir::Function;
use solx_mlir::FunctionDispatch;
use solx_mlir::FunctionKind;
use solx_mlir::FunctionOrigin;
use solx_mlir::Place;
use solx_mlir::StateMutability;
use solx_mlir::Type as MlirType;
use solx_utils::DataLocation;

use crate::scope::contract::ContractScope;
use crate::scope::function::FunctionScope;
use crate::scope::source_unit::SourceUnitScope;

impl<'source_unit, 'context> ContractScope<'source_unit, 'context> {
    /// Emits every state variable's inline initializer (`T x = <expr>;`) in storage order over the
    /// hierarchy into the function the creation code calls ahead of the constructor's checks,
    /// storing each into its place. Reference-typed slots take a `sol.copy`; value-typed places
    /// convert to the declared element type and `sol.store`. Each initializer's place and store
    /// carry its declaration's location.
    pub fn initializer(&mut self) {
        let initializers: Vec<(StateVariableDefinition, Expression)> = self
            .object
            .state_variables()
            .into_iter()
            .filter(|state_variable| {
                matches!(
                    state_variable.attributes().mutability(),
                    StateVariableMutability::Mutable | StateVariableMutability::Immutable
                )
            })
            .filter_map(|state_variable| {
                let initializer = state_variable.value()?;
                Some((state_variable, initializer))
            })
            .collect();
        if initializers.is_empty() {
            return;
        }
        let entry = Function::initializer().define(
            SourceUnitScope::INITIALIZER_NAME,
            None,
            FunctionDispatch::Kind(FunctionKind::Initializer),
            FunctionOrigin::Synthesized,
            StateMutability::NonPayable,
            self,
            self.contract.body,
        );
        self.function(entry, &Function::initializer(), |scope| {
            for (state_variable, initializer) in initializers {
                scope.at_node(&state_variable, |scope| {
                    let (storage_ref, element_type) = scope.state_variable_place(&state_variable);
                    if storage_ref.r#type() == element_type {
                        storage_ref.copy_from(scope.expression(&initializer), scope);
                    } else {
                        storage_ref.store(scope.converted(&initializer, element_type), scope);
                    }
                });
            }
            scope.current_block().r#return(&[], scope);
        });
    }
}

impl<'contract, 'source_unit, 'context> FunctionScope<'contract, 'source_unit, 'context> {
    /// The `sol.addr_of` place of the state variable's storage slot or creation cell together with
    /// its element MLIR type, following the `Sol_GepOp` rule that a reference-typed element in
    /// storage is its own address.
    pub fn state_variable_place(
        &mut self,
        state_variable: &StateVariableDefinition,
    ) -> (Place<'context>, MlirType<'context>) {
        let declared_type = state_variable
            .get_type()
            .expect("binder types every state variable");
        let element_type = self.resolve_type(&declared_type, None);
        (
            Place::addr_of(
                &SourceUnitScope::state_variable_symbol(state_variable),
                self.pointer_type(
                    &declared_type,
                    element_type,
                    DataLocation::from(state_variable.attributes().mutability()),
                ),
                self,
            ),
            element_type,
        )
    }
}

impl<'context> SourceUnitScope<'context> {
    /// The state variable's symbol. An immutable's is the node id alone, which is its key in
    /// `immutableReferences`; the rest qualify the name with it, since names alone collide.
    pub fn state_variable_symbol(state_variable: &StateVariableDefinition) -> String {
        match state_variable.attributes().mutability() {
            StateVariableMutability::Immutable => state_variable.node_id().to_string(),
            _ => format!(
                "{}_{}",
                state_variable.name().name(),
                state_variable.node_id(),
            ),
        }
    }
}
