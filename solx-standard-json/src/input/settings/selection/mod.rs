//!
//! The `solc --standard-json` expected output selection.
//!

pub mod selector;

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use self::selector::Selector;

///
/// The `solc --standard-json` expected output selection.
///
#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Selection {
    /// Inner selection map.
    #[serde(flatten)]
    inner: BTreeMap<String, BTreeMap<String, BTreeSet<Selector>>>,
}

impl Selection {
    /// Wildcard selection.
    pub const WILDCARD: &'static str = "*";

    /// Any contract selection, used for file-level outputs such as the AST.
    pub const ANY_CONTRACT: &'static str = "";

    ///
    /// A shortcut constructor.
    ///
    pub fn new(selectors: BTreeSet<Selector>) -> Self {
        let mut file_level = BTreeMap::new();
        let mut contract_level = BTreeMap::new();

        let mut per_file_selectors = BTreeSet::new();
        if selectors.contains(&Selector::AST) {
            per_file_selectors.insert(Selector::AST);
        }
        if selectors.contains(&Selector::Benchmarks) {
            per_file_selectors.insert(Selector::Benchmarks);
        }
        let mut per_contract_selectors = selectors;
        per_contract_selectors.remove(&Selector::AST);

        if !per_file_selectors.is_empty() {
            contract_level.insert(Self::ANY_CONTRACT.to_owned(), per_file_selectors);
        }
        if !per_contract_selectors.is_empty() {
            contract_level.insert(Self::WILDCARD.to_owned(), per_contract_selectors);
        }
        if !contract_level.is_empty() {
            file_level.insert(Self::WILDCARD.to_owned(), contract_level);
        }
        Self { inner: file_level }
    }

    ///
    /// Checks if the output element of the specified contract is selected.
    ///
    pub fn check_selection(&self, path: &str, name: Option<&str>, selector: Selector) -> bool {
        [Self::WILDCARD, path].into_iter().any(|file_key| {
            let Some(file) = self.inner.get(file_key) else {
                return false;
            };
            if matches!(
                selector,
                Selector::AST | Selector::DebugSymbols | Selector::Benchmarks
            ) {
                return [Self::ANY_CONTRACT, path].into_iter().any(|contract_key| {
                    file.get(contract_key)
                        .is_some_and(|any| any.contains(&Selector::Any) || any.contains(&selector))
                });
            }
            [Some(Self::WILDCARD), name]
                .into_iter()
                .flatten()
                .any(|contract_key| {
                    let Some(contract) = file.get(contract_key) else {
                        return false;
                    };
                    match selector {
                        Selector::MethodIdentifiers | Selector::GasEstimates
                            if contract.contains(&Selector::EVM) =>
                        {
                            true
                        }
                        Selector::BytecodeObject
                        | Selector::BytecodeLLVMAssembly
                        | Selector::BytecodeOpcodes
                        | Selector::BytecodeLinkReferences
                        | Selector::BytecodeSourceMap
                        | Selector::BytecodeDebugInfo
                        | Selector::BytecodeFunctionDebugData
                        | Selector::BytecodeGeneratedSources
                        | Selector::BytecodeCBORAuxdata
                            if contract.contains(&Selector::Bytecode)
                                || contract.contains(&Selector::EVM) =>
                        {
                            true
                        }
                        Selector::RuntimeBytecodeObject
                        | Selector::RuntimeBytecodeLLVMAssembly
                        | Selector::RuntimeBytecodeOpcodes
                        | Selector::RuntimeBytecodeLinkReferences
                        | Selector::RuntimeBytecodeImmutableReferences
                        | Selector::RuntimeBytecodeSourceMap
                        | Selector::RuntimeBytecodeDebugInfo
                        | Selector::RuntimeBytecodeFunctionDebugData
                        | Selector::RuntimeBytecodeGeneratedSources
                        | Selector::RuntimeBytecodeCBORAuxdata
                            if contract.contains(&Selector::RuntimeBytecode)
                                || contract.contains(&Selector::EVM) =>
                        {
                            true
                        }
                        selector
                            if contract.contains(&Selector::Any)
                                || contract.contains(&selector) =>
                        {
                            true
                        }
                        _ => false,
                    }
                })
        })
    }

    ///
    /// Checks if the bytecode, or an output read off the emitted bytecode, is requested for at
    /// least one contract.
    ///
    pub fn is_bytecode_set_for_any(&self) -> bool {
        for file in self.inner.values() {
            for contract in file.values() {
                if contract.contains(&Selector::Any)
                    || contract.contains(&Selector::EVM)
                    || contract.contains(&Selector::Bytecode)
                    || contract.contains(&Selector::BytecodeObject)
                    || contract.contains(&Selector::BytecodeLinkReferences)
                    || contract.contains(&Selector::BytecodeCBORAuxdata)
                    || contract.contains(&Selector::RuntimeBytecode)
                    || contract.contains(&Selector::RuntimeBytecodeObject)
                    || contract.contains(&Selector::RuntimeBytecodeLinkReferences)
                    || contract.contains(&Selector::RuntimeBytecodeImmutableReferences)
                    || contract.contains(&Selector::RuntimeBytecodeCBORAuxdata)
                {
                    return true;
                }
            }
        }
        false
    }

    ///
    /// Checks if an output only codegen produces is requested for the specified contract.
    ///
    pub fn is_codegen_set(&self, path: &str, name: &str) -> bool {
        [Self::WILDCARD, path]
            .into_iter()
            .filter_map(|file_key| self.inner.get(file_key))
            .flat_map(|file| {
                [Self::WILDCARD, name]
                    .into_iter()
                    .filter_map(|contract_key| file.get(contract_key))
            })
            .flatten()
            .any(Selector::is_codegen)
    }

    ///
    /// Checks if the debug info is requested for at least one contract.
    ///
    /// Used to reject debug info requests for non-Solidity input, so umbrella selectors
    /// such as `evm.bytecode` do not count: they must remain valid for all languages.
    ///
    pub fn is_debug_info_set_for_any(&self) -> bool {
        for file in self.inner.values() {
            for contract in file.values() {
                if contract.contains(&Selector::EVM)
                    || contract.contains(&Selector::BytecodeDebugInfo)
                    || contract.contains(&Selector::RuntimeBytecodeDebugInfo)
                {
                    return true;
                }
            }
        }
        false
    }

    ///
    /// Checks if the debug info will be emitted for at least one contract.
    ///
    /// Unlike [`Self::is_debug_info_set_for_any`], this also counts every umbrella selector
    /// under which `check_selection` emits debug info: the `*` wildcard and the `evm` /
    /// `evm.bytecode` / `evm.deployedBytecode` groups.
    ///
    pub fn is_debug_info_emitted_for_any(&self) -> bool {
        for file in self.inner.values() {
            for contract in file.values() {
                if contract.contains(&Selector::Any)
                    || contract.contains(&Selector::EVM)
                    || contract.contains(&Selector::Bytecode)
                    || contract.contains(&Selector::BytecodeDebugInfo)
                    || contract.contains(&Selector::RuntimeBytecode)
                    || contract.contains(&Selector::RuntimeBytecodeDebugInfo)
                {
                    return true;
                }
            }
        }
        false
    }

    ///
    /// Whether the selection is empty.
    ///
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }
}
