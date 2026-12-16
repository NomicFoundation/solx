//!
//! Test common utilities.
//!

#![allow(dead_code)]

use std::path::PathBuf;

use assert_cmd::Command;

/// Returns a path under `tests/data/contracts/` for test contract files.
macro_rules! contract {
    ($relative:literal) => {
        concat!("tests/data/contracts/", $relative)
    };
}
pub(crate) use contract;

/// Returns a path under `tests/data/abi/` for expected JSON ABI files.
macro_rules! abi {
    ($relative:literal) => {
        concat!("tests/data/abi/", $relative)
    };
}
pub(crate) use abi;

/// Returns a path under `tests/data/storage_layout/` for expected storage layout files.
macro_rules! storage_layout {
    ($relative:literal) => {
        concat!("tests/data/storage_layout/", $relative)
    };
}
pub(crate) use storage_layout;

/// Returns a path under `tests/data/standard_json_input/` for standard JSON input files.
macro_rules! standard_json {
    ($relative:literal) => {
        concat!("tests/data/standard_json_input/", $relative)
    };
}
pub(crate) use standard_json;

/// Returns a path under `tests/data/standard_json_output/` for expected standard JSON outputs.
macro_rules! standard_json_output {
    ($relative:literal) => {
        concat!("tests/data/standard_json_output/", $relative)
    };
}
pub(crate) use standard_json_output;

/// Returns a path under `tests/data/debug_symbols/` for expected `debugSymbols` outputs.
macro_rules! debug_symbols {
    ($relative:literal) => {
        concat!("tests/data/debug_symbols/", $relative)
    };
}
pub(crate) use debug_symbols;

/// A two-entry CBOR map whose first entry is `ipfs` with a 34-byte value.
pub const CBOR_IPFS_HASH_PREFIX: &str = "a264697066735822";

/// The `slang` key and the header of its 3-byte version, which every trailer holds.
pub const CBOR_COMPILER_ENTRY: &str = "65736c616e6743";

/// A one-entry CBOR map whose entry is `slang`: the trailer without a metadata hash.
pub const CBOR_WITHOUT_HASH_PREFIX: &str = "a165736c616e67";

pub const TEST_SOLIDITY_CONTRACT: &str = contract!("solidity/SlangTest.sol");
pub const TEST_YUL_CONTRACT: &str = contract!("yul/Test.yul");
pub const TEST_LLVM_IR_CONTRACT: &str = contract!("llvm_ir/Test.ll");
pub const TEST_SOLIDITY_STANDARD_JSON: &str = standard_json!("solidity.json");
pub const TEST_MLIR_CREATION_STANDARD_JSON: &str = standard_json!("mlir_creation.json");

///
/// Setup required test dependencies.
///
pub fn setup() -> anyhow::Result<()> {
    let solx_bin = Command::new(assert_cmd::cargo::cargo_bin!(env!("CARGO_PKG_NAME")));
    let _ = solx_core::process::EXECUTABLE.set(PathBuf::from(solx_bin.get_program()));

    inkwell::support::enable_llvm_pretty_stack_trace();

    Ok(())
}
