//!
//! CLI tests for the eponymous option.
//!

use predicates::prelude::*;
use tempfile::TempDir;
use test_case::test_case;

#[test]
fn bin() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[crate::common::TEST_LLVM_IR_CONTRACT, "--llvm-ir", "--bin"];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains("Binary"));

    Ok(())
}

#[test]
fn stdin() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--llvm-ir",
        "--bin",
        solx_standard_json::InputSource::STDIN_INPUT_IDENTIFIER,
    ];

    let result = crate::cli::execute_solx_with_stdin(args, crate::common::TEST_LLVM_IR_CONTRACT)?;

    result
        .success()
        .stdout(predicate::str::contains("Binary").count(1));

    Ok(())
}

#[test]
fn asm() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[crate::common::TEST_LLVM_IR_CONTRACT, "--llvm-ir", "--asm"];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("assembly"));

    Ok(())
}

#[test]
fn metadata() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        crate::common::TEST_LLVM_IR_CONTRACT,
        "--llvm-ir",
        "--metadata",
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("Metadata"));

    Ok(())
}

#[test_case("--ast-json")]
#[test_case("--abi")]
#[test_case("--hashes")]
#[test_case("--userdoc")]
#[test_case("--devdoc")]
#[test_case("--storage-layout")]
#[test_case("--transient-storage-layout")]
fn unavailable(flag: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[crate::common::TEST_LLVM_IR_CONTRACT, "--llvm-ir", flag];

    let result = crate::cli::execute_solx(args)?;
    result.failure().stderr(predicate::str::contains(
        "can be only emitted for Solidity contracts",
    ));

    Ok(())
}

#[test]
fn invalid_input_text() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--llvm-ir", "--bin", "tests/data/broken.bad"];

    let result = crate::cli::execute_solx(args)?;
    result
        .failure()
        .stderr(predicate::str::contains("error: expected top-level entity"));

    Ok(())
}

#[test]
fn invalid_input_solidity() -> anyhow::Result<()> {
    crate::common::setup()?;
    let args = &[crate::common::TEST_SOLIDITY_CONTRACT, "--llvm-ir", "--bin"];

    let result = crate::cli::execute_solx(args)?;
    result
        .failure()
        .stderr(predicate::str::contains("error: expected top-level entity"));

    Ok(())
}

#[test]
fn invalid_input_llvm_ir() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--llvm-ir",
        "--bin",
        crate::common::contract!("llvm_ir/Invalid.ll"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result.failure().stderr(predicate::str::contains(
        "error: use of undefined value \'%runtime\'",
    ));

    Ok(())
}

#[test]
fn missing_file() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--llvm-ir", "--bin", "tests/data/non_existent"];

    let result = crate::cli::execute_solx(args)?;
    result
        .failure()
        .stderr(predicate::str::contains("reading:"));

    Ok(())
}

#[test]
fn linker_error() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--llvm-ir",
        "--bin",
        crate::common::contract!("llvm_ir/LinkerError.ll"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result.failure().stderr(predicate::str::contains(
        "LLVM error: cannot evaluate undefined symbol 'foo'",
    ));

    Ok(())
}

#[test]
fn unsupported_calling_convention() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--llvm-ir",
        "--bin",
        crate::common::contract!("llvm_ir/UnsupportedCallingConvention.ll"),
    ];

    let result = crate::cli::execute_solx(args)?;
    // LLVM exits at the call in `f`, before it lowers `g`.
    result
        .failure()
        .stderr(predicate::str::contains(
            "EVM doesn't support language-specific or target-specific calling conventions yet",
        ))
        .stderr(predicate::str::contains("EVM doesn't support non-C calling conventions").not());

    Ok(())
}

#[test]
fn excess_mode_standard_json() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        crate::common::TEST_LLVM_IR_CONTRACT,
        "--llvm-ir",
        "--standard-json",
    ];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains(
        "Only one mode is allowed at the same time",
    ));

    Ok(())
}

#[test]
fn standard_json() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("llvm_ir_urls.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"bytecode\""))
        .stdout(predicate::str::contains("\"object\""));

    Ok(())
}

#[test]
fn standard_json_invalid() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("llvm_ir_urls_invalid.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains(
        "error: use of undefined value '%runtime'",
    ));

    Ok(())
}

#[test_case(
    crate::common::standard_json!("llvm_ir_urls_missing_file.json"),
    crate::common::standard_json_output!("llvm_ir_urls_missing_file.json");
    "missing_file"
)]
#[test_case(
    crate::common::standard_json!("llvm_ir_urls_partial.json"),
    crate::common::standard_json_output!("llvm_ir_urls_partial.json");
    "partial"
)]
#[test_case(
    crate::common::standard_json!("llvm_ir_urls_invalid_source.json"),
    crate::common::standard_json_output!("llvm_ir_urls_invalid_source.json");
    "invalid_source"
)]
fn source_urls(input: &str, expected: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let result = crate::cli::execute_solx(&["--standard-json", input])?.success();
    let output: serde_json::Value = serde_json::from_slice(&result.get_output().stdout)?;
    let expected: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(expected)?)?;
    assert_eq!(output, expected);

    Ok(())
}

#[test]
fn standard_json_debug_info() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("llvm_ir_urls_debug_info.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains(
        "Error: Debug info is only supported for Solidity source code input.",
    ));

    Ok(())
}

#[test]
fn bin_runtime() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        crate::common::TEST_LLVM_IR_CONTRACT,
        "--llvm-ir",
        "--bin-runtime",
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("Binary of the runtime part"));

    Ok(())
}

#[test]
fn output_dir() -> anyhow::Result<()> {
    crate::common::setup()?;

    let output_directory = TempDir::with_prefix("solx_llvm_ir_output")?;

    let args = &[
        crate::common::TEST_LLVM_IR_CONTRACT,
        "--llvm-ir",
        "--bin",
        "--asm",
        "--output-dir",
        output_directory.path().to_str().expect("Always valid"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stderr(predicate::str::contains("Compiler run successful"));

    Ok(())
}

#[test]
fn debug_info_error() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        crate::common::TEST_LLVM_IR_CONTRACT,
        "--llvm-ir",
        "--debug-info",
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .failure()
        .stderr(predicate::str::contains("can be only emitted for Solidity"));

    Ok(())
}
