//!
//! The ABI outputs of a definition in standard-JSON form: the JSON ABI and the storage layouts
//! Slang computes and serializes in solc's spelling, and the `evm.methodIdentifiers` map.
//!

use std::collections::BTreeMap;

use slang_solidity_v2::abi::StorageLayout;
use slang_solidity_v2::ast::ContractDefinition;
use slang_solidity_v2::ast::FunctionDefinition;
use slang_solidity_v2::ast::FunctionKind;
use slang_solidity_v2::ast::Identifier;
use slang_solidity_v2::ast::InterfaceDefinition;
use slang_solidity_v2::ast::LibraryDefinition;
use slang_solidity_v2::ast::SourceUnitMember;
use slang_solidity_v2::ast::StateVariableDefinition;
use slang_solidity_v2::compilation::FileId;

use crate::contract::object::Object;
use crate::error::Error;

/// A source-unit member that has an ABI, whether or not it deploys an object.
pub enum AbiDefinition<'unit> {
    /// A contract, abstract or not.
    Contract(ContractDefinition<'unit>),
    /// An interface.
    Interface(InterfaceDefinition<'unit>),
    /// A library.
    Library(LibraryDefinition<'unit>),
}

impl<'unit> AbiDefinition<'unit> {
    /// The definition `member` declares, or `None` for a member with no ABI.
    pub fn from_member(member: &SourceUnitMember<'unit>) -> Option<Self> {
        match member {
            SourceUnitMember::ContractDefinition(node) => Some(Self::Contract(*node)),
            SourceUnitMember::InterfaceDefinition(node) => Some(Self::Interface(*node)),
            SourceUnitMember::LibraryDefinition(node) => Some(Self::Library(*node)),
            _ => None,
        }
    }

    /// The definition's name.
    pub fn name(&self) -> Identifier<'unit> {
        match self {
            Self::Contract(node) => node.name(),
            Self::Interface(node) => node.name(),
            Self::Library(node) => node.name(),
        }
    }

    /// The file that declares the definition.
    pub fn file_id(&self) -> &'unit FileId {
        match self {
            Self::Contract(node) => node.get_file_id(),
            Self::Interface(node) => node.get_file_id(),
            Self::Library(node) => node.get_file_id(),
        }
    }

    /// The `abi` value: Slang's entries in solc's JSON-ABI spelling.
    ///
    /// # Errors
    ///
    /// Returns the error of an input Slang accepts without diagnosing but cannot answer, such as
    /// an interface with a contract base.
    pub fn abi(&self) -> Result<serde_json::Value, Error> {
        let abi = match self {
            Self::Contract(node) => node.compute_abi(),
            Self::Interface(node) => node.compute_abi(),
            Self::Library(node) => node.compute_abi(),
        }
        .ok_or_else(|| Error::Abi(self.name().name().to_owned()))?;
        Ok(serde_json::to_value(&abi)
            .expect("Slang's ABI serializer writes only string-keyed maps"))
    }

    /// The `storageLayout` value.
    ///
    /// # Errors
    ///
    /// Returns the error of a storage Slang cannot lay out.
    pub fn storage_layout(&self) -> Result<serde_json::Value, Error> {
        let layout = match self {
            Self::Contract(node) => node.compute_storage_layout(),
            // Slang rejects state variables in interfaces and non-constant ones in libraries.
            // TODO: take these from Slang once it lays out interfaces and libraries.
            Self::Interface(_) | Self::Library(_) => Some(StorageLayout::default()),
        }
        .ok_or_else(|| Error::StorageLayout(self.name().name().to_owned()))?;
        Ok(serde_json::to_value(&layout)
            .expect("Slang's storage layout serializer writes only string-keyed maps"))
    }

    /// The `transientStorageLayout` value.
    ///
    /// # Errors
    ///
    /// Returns the error of a transient storage Slang cannot lay out.
    pub fn transient_storage_layout(&self) -> Result<serde_json::Value, Error> {
        let layout = match self {
            Self::Contract(node) => node.compute_transient_storage_layout(),
            // Slang rejects state variables in interfaces and non-constant ones in libraries.
            // TODO: take these from Slang once it lays out interfaces and libraries.
            Self::Interface(_) | Self::Library(_) => Some(StorageLayout::default()),
        }
        .ok_or_else(|| Error::TransientStorageLayout(self.name().name().to_owned()))?;
        Ok(serde_json::to_value(&layout)
            .expect("Slang's storage layout serializer writes only string-keyed maps"))
    }

    /// The `evm.methodIdentifiers` map: each externally dispatchable function of the hierarchy
    /// keyed by the signature its selector hashes, each public state variable by its canonical
    /// one, selectors in lower-case hex.
    pub fn method_identifiers(&self) -> BTreeMap<String, String> {
        match self {
            Self::Contract(node) => Self::method_identifiers_over(
                node.linearised_functions(),
                node.linearised_state_variables(),
            ),
            Self::Interface(node) => {
                Self::method_identifiers_over(node.linearised_functions(), Vec::new())
            }
            Self::Library(node) => {
                Self::method_identifiers_over(node.functions(), node.state_variables())
            }
        }
    }

    /// The object the definition deploys, or `None` for an interface or an abstract contract,
    /// which deploy nothing.
    pub fn into_object(self) -> Option<Object<'unit>> {
        match self {
            Self::Contract(node) if node.is_abstract() => None,
            Self::Contract(node) => Some(Object::Contract(node)),
            Self::Interface(_) => None,
            Self::Library(node) => Some(Object::Library(node)),
        }
    }

    /// A function that is not a regular, externally visible one, or a state variable that is not
    /// public, has no selector and is skipped.
    fn method_identifiers_over(
        functions: Vec<FunctionDefinition>,
        state_variables: Vec<StateVariableDefinition>,
    ) -> BTreeMap<String, String> {
        functions
            .into_iter()
            .filter(|function| {
                matches!(function.kind(), FunctionKind::Regular) && function.is_externally_visible()
            })
            .map(|function| {
                (
                    function
                        .compute_selector_signature()
                        .expect("an externally visible function has a selector signature"),
                    function
                        .compute_selector()
                        .expect("an externally visible function has a selector"),
                )
            })
            .chain(
                state_variables
                    .into_iter()
                    .filter(StateVariableDefinition::is_externally_visible)
                    .map(|state_variable| {
                        (
                            state_variable
                                .compute_canonical_signature()
                                .expect("a public state variable has a canonical signature"),
                            state_variable
                                .compute_selector()
                                .expect("a public state variable has a selector"),
                        )
                    }),
            )
            .map(|(signature, selector)| (signature, format!("{selector:08x}")))
            .collect()
    }
}
