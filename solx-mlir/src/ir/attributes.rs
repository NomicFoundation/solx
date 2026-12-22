//!
//! Sol dialect attribute enums for MLIR code generation.
//!

use slang_solidity_v2::ast::FunctionMutability;
use slang_solidity_v2::ast::FunctionTypeMutability;

use crate::ffi;

sol_dialect_attribute! {
    /// Sol dialect contract kind.
    #[derive(serde::Serialize, serde::Deserialize)]
    #[serde(rename_all = "lowercase")]
    ContractKind => ffi::solxCreateContractKindAttr {
        /// Interface contract.
        Interface = 0,
        /// Regular contract.
        Contract = 1,
        /// Library contract.
        Library = 2,
    }
}

sol_dialect_attribute! {
    /// Sol dialect function kind. Regular functions do not carry a kind attribute.
    FunctionKind => ffi::solxCreateFunctionKindAttr {
        /// Constructor function.
        Constructor = 0,
        /// Fallback function.
        Fallback = 1,
        /// Receive function.
        Receive = 2,
        /// The function that runs the state variable initializers.
        Initializer = 3,
    }
}

sol_dialect_attribute! {
    /// Sol dialect state mutability.
    #[derive(serde::Serialize, serde::Deserialize)]
    #[serde(rename_all = "lowercase")]
    StateMutability => ffi::solxCreateStateMutabilityAttr {
        /// No state reads or writes.
        Pure = 0,
        /// Reads state, no writes.
        View = 1,
        /// Reads and writes state, no ether.
        NonPayable = 2,
        /// Can receive ether.
        Payable = 3,
    }
}

impl StateMutability {
    /// Whether a callee of this mutability dispatches through a static call.
    pub fn is_static(self) -> bool {
        match self {
            Self::Pure | Self::View => true,
            Self::NonPayable | Self::Payable => false,
        }
    }
}

impl From<FunctionMutability> for StateMutability {
    fn from(mutability: FunctionMutability) -> Self {
        match mutability {
            FunctionMutability::Pure => Self::Pure,
            FunctionMutability::View => Self::View,
            FunctionMutability::Payable => Self::Payable,
            FunctionMutability::NonPayable => Self::NonPayable,
        }
    }
}

impl From<FunctionTypeMutability> for StateMutability {
    fn from(mutability: FunctionTypeMutability) -> Self {
        match mutability {
            FunctionTypeMutability::Pure => Self::Pure,
            FunctionTypeMutability::View => Self::View,
            FunctionTypeMutability::Payable => Self::Payable,
            FunctionTypeMutability::NonPayable => Self::NonPayable,
        }
    }
}

predicate_attribute! {
    /// Sol dialect `sol.cmp` predicate values. Signedness is carried by the operand type, not the
    /// predicate.
    CmpPredicate {
        /// Equal.
        Eq = 0,
        /// Not equal.
        Ne = 1,
        /// Less than.
        Lt = 2,
        /// Less than or equal.
        Le = 3,
        /// Greater than.
        Gt = 4,
        /// Greater than or equal.
        Ge = 5,
    }
}
