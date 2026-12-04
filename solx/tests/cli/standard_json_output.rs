//!
//! CLI tests for standard JSON output structure and format.
//!
//! These tests exercise code paths in `solx-standard-json/src/output/mod.rs`
//! including output pruning, method identifiers, multi-contract output, etc.
//!

use predicates::prelude::*;
use test_case::test_case;

#[test]
fn method_identifiers() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_method_identifiers.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"methodIdentifiers\""))
        .stdout(predicate::str::contains("foo()"))
        .stdout(predicate::str::contains("bar(uint256)"))
        .stdout(predicate::str::contains("\"object\""));

    Ok(())
}

#[test]
fn multi_contract() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_multi_contract.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"First\""))
        .stdout(predicate::str::contains("\"Second\""))
        .stdout(predicate::str::contains("\"methodIdentifiers\""))
        .stdout(predicate::str::contains("\"opcodes\""));

    Ok(())
}

#[test]
fn multi_contract_bytecodes() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_multi_contract.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"bytecode\""))
        .stdout(predicate::str::contains("\"deployedBytecode\""))
        .stdout(predicate::str::contains("\"sourceMap\""));

    Ok(())
}

#[test]
fn gas_estimates() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_gas_estimates.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"gasEstimates\""))
        .stdout(predicate::str::contains("\"object\""));

    Ok(())
}

#[test_case(crate::common::TEST_SOLIDITY_STANDARD_JSON)]
#[test_case(crate::common::standard_json!("solidity_method_identifiers.json"))]
#[test_case(crate::common::standard_json!("solidity_multi_contract.json"))]
fn output_has_no_errors(path: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json", path];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"severity\":\"error\"").not());

    Ok(())
}

#[test]
fn yul_standard_json_is_rejected() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json", crate::common::standard_json!("yul.json")];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("Yul is not supported yet."));

    Ok(())
}

#[test]
#[ignore = "solx does not lower Yul yet"]
fn yul_standard_json_output_has_contracts() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json", crate::common::standard_json!("yul.json")];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"contracts\""))
        .stdout(predicate::str::contains("\"object\""))
        .stdout(predicate::str::contains("\"llvmAssembly\""));

    Ok(())
}

#[test]
#[ignore = "solx does not lower Yul yet"]
fn yul_bytecode_umbrella_selection_is_not_rejected() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("yul_bytecode_umbrella.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"object\""))
        .stdout(
            predicate::str::contains("Debug info is only supported for Solidity source code input")
                .not(),
        );

    Ok(())
}

#[test_case(crate::common::standard_json!("metadata_hash_ipfs_and_metadata.json"), true, true)]
#[test_case(crate::common::standard_json!("metadata_hash_ipfs_no_metadata.json"), true, false)]
#[test_case(crate::common::standard_json!("metadata_hash_none_and_metadata.json"), false, true)]
#[test_case(crate::common::standard_json!("metadata_hash_none_no_metadata.json"), false, false)]
fn metadata_hash_variants(
    path: &str,
    expect_ipfs_marker: bool,
    expect_metadata: bool,
) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json", path];

    let result = crate::cli::execute_solx(args)?;
    let mut assertion = result.success();
    if expect_ipfs_marker {
        assertion = assertion.stdout(predicate::str::contains(
            crate::common::CBOR_IPFS_HASH_PREFIX,
        ));
    } else {
        assertion = assertion.stdout(predicate::str::contains(
            crate::common::CBOR_WITHOUT_HASH_PREFIX,
        ));
    }
    if expect_metadata {
        assertion.stdout(predicate::str::contains("\"metadata\""));
    } else {
        assertion.stdout(predicate::str::contains("\"metadata\"").not());
    }

    Ok(())
}

#[test]
fn error_output_has_formatted_message() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_invalid.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"formattedMessage\""))
        .stdout(predicate::str::contains("\"severity\""))
        .stdout(predicate::str::contains("\"type\""))
        .stdout(predicate::str::contains("syntax/unexpected-terminal"));

    Ok(())
}

#[test]
fn error_output_has_source_location() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_invalid.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"sourceLocation\""))
        .stdout(predicate::str::contains("\"file\""))
        .stdout(predicate::str::contains("\"start\""))
        .stdout(predicate::str::contains("\"end\""));

    Ok(())
}

#[test]
fn error_location_uses_its_own_source() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_invalid_second_source.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("--> B.sol:6:19"))
        .stdout(predicate::str::contains("\\n 6 |         return 1 +;\\n"));

    Ok(())
}

#[test]
fn error_output_component_is_general() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_invalid.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"component\":\"general\""));

    Ok(())
}

#[test_case(crate::common::standard_json!("solidity_missing_sources.json"), "missing field `sources`")]
fn error_messages(path: &str, expected_message: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json", path];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains(expected_message));

    Ok(())
}

#[test]
fn warning_output_has_correct_severity() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::TEST_SOLIDITY_STANDARD_JSON,
        "--optimization-size-fallback",
    ];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains(
        "Size optimization fallback must be specified in standard JSON input settings.",
    ));

    Ok(())
}

#[test_case("syntax/missing-version-pragma")]
fn warning_output_has_slang_error_code_and_contracts(slang_error_code: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_missing_version_pragma.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains(format!(
            "\"slangErrorCode\":\"{slang_error_code}\""
        )))
        .stdout(predicate::str::contains("\"errorCode\"").not())
        .stdout(predicate::str::contains("\"severity\":\"warning\""))
        .stdout(predicate::str::contains("\"bytecode\""));

    Ok(())
}

#[test_case("syntax/unexpected-terminal")]
fn error_output_has_slang_error_code(slang_error_code: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_invalid.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains(format!(
            "\"slangErrorCode\":\"{slang_error_code}\""
        )))
        .stdout(predicate::str::contains("\"errorCode\"").not())
        .stdout(predicate::str::contains("\"severity\":\"error\""));

    Ok(())
}

#[test]
fn bytecode_size_warnings_have_error_code() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_bytecode_size.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"errorCode\":\"3860\""))
        .stdout(predicate::str::contains("\"errorCode\":\"5574\""))
        .stdout(predicate::str::contains("\"slangErrorCode\"").not());

    Ok(())
}

#[test]
fn select_none_produces_empty_contracts() -> anyhow::Result<()> {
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
        .stdout(predicate::str::contains("\"deployedBytecode\"").not());

    Ok(())
}

#[test_case(crate::common::standard_json!("select_evm_bytecode.json"), "bytecode")]
#[test_case(crate::common::standard_json!("select_evm_deployed_bytecode.json"), "deployedBytecode")]
fn select_specific_bytecode(path: &str, expected_key: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json", path];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains(expected_key));

    Ok(())
}

#[test_case(crate::common::standard_json!("select_evm_bytecode_debug_info.json"), "bytecode")]
#[test_case(crate::common::standard_json!("select_evm_deployed_bytecode_debug_info.json"), "deployedBytecode")]
fn select_specific_debug_info(path: &str, expected_key: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json", path];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains(expected_key))
        .stdout(predicate::str::contains("\"debugInfo\"").count(1));

    Ok(())
}

#[test]
fn via_ir_output_structure() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_via_ir.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"abi\""))
        .stdout(predicate::str::contains("\"object\""))
        .stdout(predicate::str::contains("\"deployedBytecode\""))
        .stdout(predicate::str::contains("\"metadata\""));

    Ok(())
}

#[test]
fn via_ir_is_ignored() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_via_ir.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains(
        "viaIR is ignored: Slang has a single compilation pipeline.",
    ));

    Ok(())
}

#[test]
fn both_content_and_urls_error() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_both_content_and_urls.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains(
        "Both `content` and `urls` cannot be set",
    ));

    Ok(())
}

#[test]
fn remappings_in_standard_json() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_with_remappings.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"object\""))
        .stdout(predicate::str::contains("\"severity\":\"error\"").not());

    Ok(())
}

#[test]
fn evm_version_in_standard_json() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_with_evm_version.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"object\""))
        .stdout(predicate::str::contains("\"severity\":\"error\"").not());

    Ok(())
}

#[test]
fn storage_layout_output() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_storage_layout.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"storageLayout\""))
        .stdout(predicate::str::contains("\"object\""));

    Ok(())
}

#[test]
fn abi_only_output() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_abi_only.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"abi\""))
        .stdout(predicate::str::contains("\"name\":\"foo\""))
        .stdout(predicate::str::contains("\"name\":\"Transfer\""));

    Ok(())
}

/// An interface and an abstract contract carry an ABI and method identifiers but no bytecode, each
/// over its whole hierarchy. The expected method identifiers are solc's.
#[test]
fn abi_without_bytecode() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_abi_interface.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    let output: serde_json::Value =
        serde_json::from_slice(result.success().get_output().stdout.as_slice())?;
    let contracts = &output["contracts"]["A"];

    for (name, method_identifiers) in [
        ("IRoot", serde_json::json!({ "peek()": "59e02dd7" })),
        (
            "I",
            serde_json::json!({ "peek()": "59e02dd7", "ping(uint256)": "773acdef" }),
        ),
        (
            "Root",
            serde_json::json!({ "base()": "5001f3b5", "total()": "2ddbd13a" }),
        ),
        (
            "B",
            serde_json::json!({
                "base()": "5001f3b5",
                "count()": "06661abd",
                "pong()": "bc9748a1",
                "total()": "2ddbd13a",
            }),
        ),
    ] {
        let contract = &contracts[name];
        assert!(contract["abi"].is_array(), "{name} has an ABI");
        assert_eq!(
            contract["evm"]["methodIdentifiers"], method_identifiers,
            "{name}"
        );
        assert!(
            contract["evm"]["bytecode"].is_null(),
            "{name} has no bytecode"
        );
    }
    assert_eq!(
        contracts["L"]["evm"]["methodIdentifiers"],
        serde_json::json!({ "twice(uint256)": "3cf3bbf4" })
    );
    assert!(contracts["C"]["evm"]["bytecode"]["object"].is_string());

    Ok(())
}

/// An interface with a contract base has no ABI Slang can compute: it gets one error spanning its
/// definition.
#[test]
fn uncomputable_abi_location() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_abi_interface_contract_base.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    let output: serde_json::Value =
        serde_json::from_slice(result.success().get_output().stdout.as_slice())?;

    let errors = output["errors"].as_array().expect("errors");
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0]["severity"], "error");
    assert_eq!(
        errors[0]["sourceLocation"],
        serde_json::json!({ "file": "A", "start": 74, "end": 127 })
    );

    Ok(())
}

#[test]
#[ignore = "solx does not emit this output yet"]
fn devdoc_userdoc_output() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("solidity_devdoc_userdoc.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"devdoc\""))
        .stdout(predicate::str::contains("\"userdoc\""));

    Ok(())
}

#[test_case(crate::common::standard_json!("solidity_via_ir.json"))]
#[test_case(crate::common::standard_json!("solidity_with_remappings.json"))]
#[test_case(crate::common::standard_json!("solidity_with_evm_version.json"))]
#[test_case(crate::common::standard_json!("solidity_storage_layout.json"))]
#[test_case(crate::common::standard_json!("solidity_abi_only.json"))]
#[test_case(crate::common::standard_json!("solidity_devdoc_userdoc.json"))]
fn additional_outputs_no_errors(path: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json", path];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"severity\":\"error\"").not());

    Ok(())
}

#[test_case(crate::common::standard_json!("solidity_via_ir.json"))]
#[test_case(crate::common::standard_json!("solidity_with_remappings.json"))]
#[test_case(crate::common::standard_json!("solidity_with_evm_version.json"))]
fn additional_outputs_via_stdin(path: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json"];

    let result = crate::cli::execute_solx_with_stdin(args, path)?;
    result
        .success()
        .stdout(predicate::str::contains("\"object\""))
        .stdout(predicate::str::contains("\"severity\":\"error\"").not());

    Ok(())
}

#[test]
fn select_ast_only() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("select_ast_only.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"ast\""))
        .stdout(predicate::str::contains("\"evm\"").not())
        .stdout(predicate::str::contains("\"bytecode\"").not())
        .stdout(predicate::str::contains("\"abi\"").not());

    Ok(())
}

#[test]
#[ignore = "solx does not emit this output yet"]
fn select_wildcard_and_per_file_are_unioned() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("select_wildcard_and_per_file.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("\"abi\""))
        .stdout(predicate::str::contains("\"bytecode\""));

    Ok(())
}

#[test]
fn select_per_file_cross_file_dependency() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("select_cross_file_dependency.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("Contract path not found for hash").not())
        .stdout(predicate::str::contains("\"object\""))
        .stdout(predicate::str::contains("\"Compiler_EmitSol:A.sol:A\""))
        .stdout(predicate::str::contains("\"Compiler_EmitSol:B.sol:B\""))
        .stdout(predicate::str::contains("\"Compiler_EmitSol:C.sol:C\""))
        .stdout(predicate::str::contains("\"Compiler_EmitSol:E.sol:E\""))
        .stdout(predicate::str::contains("\"Compiler_EmitSol:E.sol:F\""))
        .stdout(predicate::str::contains("\"A.sol:A:deploy/"))
        .stdout(predicate::str::contains("\"B.sol:B:deploy/"))
        .stdout(predicate::str::contains("\"C.sol:C:deploy/"))
        .stdout(predicate::str::contains("\"E.sol:E:deploy/"))
        .stdout(predicate::str::contains("\"E.sol:F:deploy/"))
        .stdout(predicate::str::contains("A.sol:D").not());

    Ok(())
}
