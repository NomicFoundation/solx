//!
//! An assembled object ready for embedding.
//!

use super::cbor_auxdata_entry::CBORAuxdataEntry;

///
/// An assembled object ready for embedding: its relocatable ELF and the CBOR
/// trailers of its text.
///
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct AssembledObject {
    /// The assembled ELF.
    #[serde(with = "serde_bytes")]
    pub bytecode: Vec<u8>,
    /// The CBOR metadata trailers, with offsets into the ELF's text.
    pub cbor_auxdata: Vec<CBORAuxdataEntry>,
}

impl AssembledObject {
    ///
    /// A shortcut constructor.
    ///
    pub fn new(bytecode: Vec<u8>, cbor_auxdata: Vec<CBORAuxdataEntry>) -> Self {
        Self {
            bytecode,
            cbor_auxdata,
        }
    }
}
