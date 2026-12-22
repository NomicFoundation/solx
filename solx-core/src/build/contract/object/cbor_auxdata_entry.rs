//!
//! One CBOR metadata trailer in the bytecode.
//!

///
/// One CBOR metadata trailer in the bytecode.
///
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CBORAuxdataEntry {
    /// The full name of the contract owning the trailer.
    pub contract_name: String,
    /// The byte offset of the trailer from the start of the bytecode.
    pub offset: u64,
    /// The trailer length including the two trailing length bytes.
    pub length: u64,
}

impl CBORAuxdataEntry {
    ///
    /// A shortcut constructor.
    ///
    pub fn new(contract_name: String, offset: u64, length: u64) -> Self {
        Self {
            contract_name,
            offset,
            length,
        }
    }
}
