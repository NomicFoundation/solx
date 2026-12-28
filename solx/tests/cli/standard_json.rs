//!
//! CLI tests for the eponymous option.
//!

use std::io::Read;

use predicates::prelude::*;
use test_case::test_case;

#[test]
fn default() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::TEST_SOLIDITY_STANDARD_JSON,
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("bytecode"))
        .stdout(predicate::str::contains("object"));

    Ok(())
}

#[test_case(
    crate::common::standard_json!("solidity_urls_fallback.json"),
    crate::common::standard_json_output!("solidity_urls_fallback.json");
    "fallback"
)]
#[test_case(
    crate::common::standard_json!("solidity_urls_missing.json"),
    crate::common::standard_json_output!("solidity_urls_missing.json");
    "missing"
)]
#[test_case(
    crate::common::standard_json!("solidity_urls_empty.json"),
    crate::common::standard_json_output!("solidity_urls_empty.json");
    "empty"
)]
#[test_case(
    crate::common::standard_json!("solidity_urls_empty_default_evm_version_unsupported.json"),
    crate::common::standard_json_output!("solidity_urls_empty_default_evm_version_unsupported.json");
    "empty_default_evm_version_unsupported"
)]
#[test_case(
    crate::common::standard_json!("solidity_urls_partial.json"),
    crate::common::standard_json_output!("solidity_urls_partial.json");
    "partial"
)]
#[test_case(
    crate::common::standard_json!("solidity_urls_directory.json"),
    crate::common::standard_json_output!("solidity_urls_directory.json");
    "directory"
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
fn source_url_read_failure() -> anyhow::Result<()> {
    crate::common::setup()?;
    let directory = tempfile::tempdir()?;
    let source = directory.path().join("Invalid.sol");
    std::fs::write(&source, b"// \xff")?;
    let input_path = directory.path().join("input.json");
    let input = serde_json::json!({
        "language": "Solidity",
        "sources": {
            "Input.sol": {
                "urls": [source, crate::common::contract!("solidity/PragmaCaret.sol")]
            }
        },
        "settings": {}
    });
    std::fs::write(&input_path, serde_json::to_vec(&input)?)?;

    let args = &["--standard-json", input_path.to_str().expect("UTF-8 path")];
    let result = crate::cli::execute_solx(args)?.success();
    let output: serde_json::Value = serde_json::from_slice(&result.get_output().stdout)?;
    assert_eq!(output["sources"], serde_json::json!({}));
    let errors = output["errors"].as_array().expect("expected URL error");
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0]["type"], "IOError");
    assert_eq!(errors[0]["severity"], "error");
    assert!(
        errors[0]["message"]
            .as_str()
            .expect("expected URL error message")
            .contains("stream did not contain valid UTF-8")
    );
    Ok(())
}

#[test]
fn stdin() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json"];

    let result =
        crate::cli::execute_solx_with_stdin(args, crate::common::TEST_SOLIDITY_STANDARD_JSON)?;
    result
        .success()
        .stdout(predicate::str::contains("bytecode"))
        .stdout(predicate::str::contains("object"));

    Ok(())
}

#[test]
fn stdin_hyphen() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        solx_standard_json::InputSource::STDIN_INPUT_IDENTIFIER,
    ];

    let result =
        crate::cli::execute_solx_with_stdin(args, crate::common::TEST_SOLIDITY_STANDARD_JSON)?;
    result
        .success()
        .stdout(predicate::str::contains("bytecode"))
        .stdout(predicate::str::contains("object"));

    Ok(())
}

#[test]
fn deploy_time_linking() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_deploy_time_linking.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("__$32d65841735fc578113c8cbc3571729a2b$__").count(2));

    Ok(())
}

#[test]
fn recursion() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_recursion.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("bytecode"))
        .stdout(predicate::str::contains("object"));

    Ok(())
}

#[test]
fn fuzzed_simple_use_expression() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_fuzzed_simple_use_expression.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("bytecode"))
        .stdout(predicate::str::contains("object"));

    Ok(())
}

#[test]
fn invalid_input() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json", crate::common::TEST_YUL_CONTRACT];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("parsing: expected value"));

    Ok(())
}

#[test]
fn invalid_input_error() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_invalid.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("syntax/unexpected-terminal"));

    Ok(())
}

#[test]
fn invalid_path() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("non_existent.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains(
            "Standard JSON file \\\"tests/data/standard_json_input/non_existent.json\\\" reading",
        ))
        .code(solx_utils::EXIT_CODE_SUCCESS);

    Ok(())
}

#[test]
fn invalid_utf8() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("invalid_utf8.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains(
        "Standard JSON parsing: expected value",
    ));

    Ok(())
}

#[test]
fn stdin_missing() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json"];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains(
        "Standard JSON parsing: EOF while parsing",
    ));

    Ok(())
}

#[test]
fn stdin_hyphen_missing() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        solx_standard_json::InputSource::STDIN_INPUT_IDENTIFIER,
    ];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains(
        "Standard JSON parsing: EOF while parsing",
    ));

    Ok(())
}

#[test]
#[ignore = "solx does not emit this output yet"]
fn empty_sources() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_empty_sources.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("No input sources specified."));

    Ok(())
}

#[test]
fn missing_sources() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_missing_sources.json"),
    ];

    let result = crate::cli::execute_solx(args)?.success();
    let output: serde_json::Value = serde_json::from_slice(&result.get_output().stdout)?;
    let expected: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(
        crate::common::standard_json_output!("solidity_missing_sources.json"),
    )?)?;
    assert_eq!(output, expected);

    Ok(())
}

#[test]
fn metadata_hash_ipfs_and_metadata() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("metadata_hash_ipfs_and_metadata.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains(
            crate::common::CBOR_IPFS_HASH_PREFIX,
        ))
        .stdout(predicate::str::contains("\"metadata\""));

    Ok(())
}

#[test]
fn metadata_hash_ipfs_no_metadata() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("metadata_hash_ipfs_no_metadata.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains(
            crate::common::CBOR_IPFS_HASH_PREFIX,
        ))
        .stdout(predicate::str::contains("\"metadata\"").not());

    Ok(())
}

#[test]
fn metadata_hash_none_and_metadata() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("metadata_hash_none_and_metadata.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains(
            crate::common::CBOR_WITHOUT_HASH_PREFIX,
        ))
        .stdout(predicate::str::contains("\"metadata\""));

    Ok(())
}

#[test]
fn metadata_hash_none_no_metadata() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("metadata_hash_none_no_metadata.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains(
            crate::common::CBOR_WITHOUT_HASH_PREFIX,
        ))
        .stdout(predicate::str::contains("\"metadata\"").not());

    Ok(())
}

#[test]
fn select_evm() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("select_evm.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("bytecode"))
        .stdout(predicate::str::contains("deployedBytecode"))
        .stdout(predicate::str::contains("llvmAssembly"))
        .stdout(predicate::str::contains("opcodes"))
        .stdout(predicate::str::contains("linkReferences"))
        .stdout(predicate::str::contains("cborAuxdata"));

    Ok(())
}

#[test]
fn select_evm_bytecode() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("select_evm_bytecode.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("bytecode"))
        .stdout(predicate::str::contains("deployedBytecode").not())
        .stdout(predicate::str::contains("metadata").not());

    Ok(())
}

#[test]
fn select_frontend() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("select_frontend.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"A\":{\"id\":0"))
        .stdout(predicate::str::contains("\"abi\""))
        .stdout(predicate::str::contains("\"bytecode\"").not())
        .stdout(predicate::str::contains("Compiler_CreateMLIRContext").not());

    Ok(())
}

#[test_case("I", &[], &[])]
#[test_case("L", &[], &[])]
#[test_case("B", &["x"], &[])]
#[test_case("C", &["x"], &["y"])]
fn select_storage_layout(
    name: &str,
    storage: &[&str],
    transient_storage: &[&str],
) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("select_storage_layout.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    let result = result.success();
    let output: serde_json::Value = serde_json::from_slice(result.get_output().stdout.as_slice())?;
    let contract = &output["contracts"]["A"][name];
    let labels = |layout: &str| -> Vec<&str> {
        contract[layout]["storage"]
            .as_array()
            .unwrap_or_else(|| panic!("{name} has no {layout}"))
            .iter()
            .map(|variable| variable["label"].as_str().expect("the label is a string"))
            .collect()
    };
    assert_eq!(labels("storageLayout"), storage);
    assert_eq!(labels("transientStorageLayout"), transient_storage);

    Ok(())
}

#[test]
fn select_evm_deployed_bytecode() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("select_evm_deployed_bytecode.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("deployedBytecode"))
        .stdout(predicate::str::contains("bytecode").not())
        .stdout(predicate::str::contains("metadata").not());

    Ok(())
}

#[test]
fn select_evm_bytecode_opcodes() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("select_evm_bytecode_opcodes.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("opcodes"))
        .stdout(predicate::str::contains("deployedBytecode").not());

    Ok(())
}

#[test_case(crate::common::standard_json!("select_evm_bytecode_link_references.json"), "bytecode")]
#[test_case(
    crate::common::standard_json!("select_evm_deployed_bytecode_link_references.json"),
    "deployedBytecode"
)]
fn select_evm_link_references(input: &str, segment: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json", input];

    let result = crate::cli::execute_solx(args)?;
    let result = result.success();
    let output: serde_json::Value = serde_json::from_slice(result.get_output().stdout.as_slice())?;
    let bytecode = &output["contracts"]["A"]["C"]["evm"][segment];
    assert_eq!(bytecode["object"], serde_json::Value::Null);
    let references = bytecode["linkReferences"]["A"]["L"]
        .as_array()
        .expect("C links L");
    assert!(!references.is_empty());
    for reference in references {
        assert_eq!(reference["length"], 20);
    }

    Ok(())
}

#[test]
fn select_single() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("select_single.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"bytecode\"").count(1))
        .stdout(predicate::str::contains("\"deployedBytecode\"").count(1));

    Ok(())
}

#[test]
fn select_benchmarks() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("select_benchmarks.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"Compiler_ReadInput\"").count(1))
        .stdout(predicate::str::contains("\"Slang_RunStandardJSON\"").count(1))
        .stdout(predicate::str::contains("\"Compiler_BuildProject\"").count(1))
        .stdout(predicate::str::contains("\"Compiler_Compile\"").count(1))
        .stdout(predicate::str::contains("\"Compiler_Link\"").count(1))
        .stdout(predicate::str::contains("\"Compiler_WriteOutput\"").count(1));

    Ok(())
}

#[test]
fn select_none() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("select_none.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"evm\"").not())
        .stdout(predicate::str::contains("\"bytecode\"").not())
        .stdout(predicate::str::contains("\"deployedBytecode\"").not())
        .stdout(predicate::str::contains("\"benchmarks\"").not());

    Ok(())
}

#[test_case(crate::common::standard_json!("select_all.json"))]
#[test_case(crate::common::standard_json!("select_all_wildcard.json"))]
#[ignore = "solx does not emit this output yet"]
fn select_all(path: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json", path];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"ast\""))
        .stdout(predicate::str::contains("\"abi\""))
        .stdout(predicate::str::contains("\"metadata\""))
        .stdout(predicate::str::contains("\"devdoc\""))
        .stdout(predicate::str::contains("\"userdoc\""))
        .stdout(predicate::str::contains("\"storageLayout\""))
        .stdout(predicate::str::contains("\"transientStorageLayout\""))
        .stdout(predicate::str::contains("\"methodIdentifiers\""))
        .stdout(predicate::str::contains("\"legacyAssembly\""))
        .stdout(predicate::str::contains("\"gasEstimates\""))
        .stdout(predicate::str::contains("\"ir\""))
        .stdout(predicate::str::contains("\"benchmarks\"").count(3))
        .stdout(predicate::str::contains("\"evm\""))
        .stdout(predicate::str::contains("\"bytecode\""))
        .stdout(predicate::str::contains("\"deployedBytecode\""))
        .stdout(predicate::str::contains("\"object\"").count(2))
        .stdout(predicate::str::contains("\"llvmAssembly\"").count(2))
        .stdout(predicate::str::contains("\"opcodes\"").count(2))
        .stdout(predicate::str::contains("\"linkReferences\"").count(2))
        .stdout(predicate::str::contains("\"debugInfo\"").count(2))
        .stdout(predicate::str::contains("\"sourceMap\"").count(2))
        .stdout(predicate::str::contains("\"functionDebugData\"").count(2))
        .stdout(predicate::str::contains("\"generatedSources\"").count(2))
        .stdout(predicate::str::contains("\"immutableReferences\""));

    Ok(())
}

#[test]
fn debug_env_writes_input() -> anyhow::Result<()> {
    crate::common::setup()?;

    let temp_dir = tempfile::tempdir()?;
    let debug_path = temp_dir.path().join("debug_input.json");

    let input_path = crate::common::TEST_SOLIDITY_STANDARD_JSON;
    let args = &["--standard-json", input_path];

    let result = crate::cli::execute_solx_with_env_vars(
        args,
        vec![(
            solx_standard_json::STANDARD_JSON_DEBUG_ENV,
            debug_path.to_string_lossy().to_string(),
        )],
    )?;
    result
        .success()
        .stdout(predicate::str::contains("bytecode"));

    let mut debug_content = String::new();
    std::fs::File::open(&debug_path)?.read_to_string(&mut debug_content)?;
    let original_content = std::fs::read_to_string(input_path)?;
    assert_eq!(debug_content, original_content);

    Ok(())
}

#[test]
fn select_llvm_ir() -> anyhow::Result<()> {
    crate::common::setup()?;

    let result = crate::cli::execute_solx_with_stdin(
        &["--standard-json"],
        crate::common::standard_json!("select_llvm_ir.json"),
    )?;

    result.success().stdout(
        predicate::str::contains("llvmIr")
            .and(predicate::str::contains("llvmIrUnoptimized"))
            .and(predicate::str::contains("object")),
    );

    Ok(())
}

#[test]
fn select_mlir_and_llvm_ir() -> anyhow::Result<()> {
    crate::common::setup()?;

    let result = crate::cli::execute_solx_with_stdin(
        &["--standard-json"],
        crate::common::standard_json!("select_mlir_and_llvm_ir.json"),
    )?;

    result.success().stdout(
        predicate::str::contains("mlir")
            .and(predicate::str::contains("llvmIr"))
            .and(predicate::str::contains("llvmIrUnoptimized")),
    );

    Ok(())
}

#[test]
fn select_mlir() -> anyhow::Result<()> {
    crate::common::setup()?;

    let result = crate::cli::execute_solx_with_stdin(
        &["--standard-json"],
        crate::common::standard_json!("select_mlir.json"),
    )?;

    result
        .success()
        .stdout(predicate::str::contains("mlir").and(predicate::str::contains("object")))
        .stdout(predicate::str::contains("bitcode").not());

    Ok(())
}
