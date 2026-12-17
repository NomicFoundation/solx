//!
//! CLI tests for the eponymous option.
//!

use predicates::prelude::*;
use test_case::test_case;

#[test]
fn missing() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--emit-mlir=sol", crate::common::TEST_SOLIDITY_CONTRACT];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("sol.evm_version = #Osaka"));

    Ok(())
}

#[test_case(solx_utils::EVMVersion::Istanbul)]
#[test_case(solx_utils::EVMVersion::Berlin)]
#[test_case(solx_utils::EVMVersion::London)]
#[test_case(solx_utils::EVMVersion::Paris)]
#[test_case(solx_utils::EVMVersion::Shanghai)]
#[test_case(solx_utils::EVMVersion::Cancun)]
#[test_case(solx_utils::EVMVersion::Prague)]
#[test_case(solx_utils::EVMVersion::Osaka)]
fn default(evm_version: solx_utils::EVMVersion) -> anyhow::Result<()> {
    crate::common::setup()?;

    let evm_version = evm_version.to_string();
    let args = &[
        "--evm-version",
        evm_version.as_str(),
        "--bin",
        crate::common::TEST_SOLIDITY_CONTRACT,
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("Binary:\n"))
        .stderr(predicate::str::contains("is not a recognized feature").not());

    Ok(())
}

#[test_case(Some("prague"), false)]
#[test_case(None, true)]
fn clz_follows_the_version(evm_version: Option<&str>, has_clz: bool) -> anyhow::Result<()> {
    crate::common::setup()?;

    let mut args = vec!["--asm", crate::common::contract!("solidity/Clz.sol")];
    if let Some(evm_version) = evm_version {
        args.extend_from_slice(&["--evm-version", evm_version]);
    }

    let result = crate::cli::execute_solx(args.as_slice())?;
    match has_clz {
        true => result.success().stdout(predicate::str::contains("CLZ")),
        false => result.failure().stderr(predicate::str::contains(
            "This built-in was introduced in EVM target 'Osaka'.",
        )),
    };

    Ok(())
}

#[test_case(crate::common::standard_json!("solidity_clz.json"))]
#[test_case(crate::common::standard_json!("solidity_clz_with_evm_version.json"))]
fn clz_follows_the_version_standard_json(path: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &["--standard-json", path];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("CLZ"))
        .stdout(predicate::str::contains("\"severity\":\"error\"").not());

    Ok(())
}

#[test]
fn built_in_names_follow_the_version() -> anyhow::Result<()> {
    crate::common::setup()?;

    let evm_version = solx_utils::EVMVersion::Prague.to_string();
    let args = &[
        "--evm-version",
        evm_version.as_str(),
        "--bin",
        crate::common::contract!("solidity/ClzIdentifier.sol"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("Binary:\n"));

    Ok(())
}

#[test_case(solx_utils::EVMVersion::Cancun)]
#[test_case(solx_utils::EVMVersion::Prague)]
#[test_case(solx_utils::EVMVersion::Osaka)]
fn yul(evm_version: solx_utils::EVMVersion) -> anyhow::Result<()> {
    crate::common::setup()?;

    let evm_version = evm_version.to_string();
    let args = &[
        "--evm-version",
        evm_version.as_str(),
        "--yul",
        "--bin",
        crate::common::TEST_YUL_CONTRACT,
    ];

    let result = crate::cli::execute_solx(args)?;
    result.failure().stderr(predicate::str::contains(
        "EVM version is only allowed in Solidity mode",
    ));

    Ok(())
}

#[test_case(solx_utils::EVMVersion::Cancun)]
#[test_case(solx_utils::EVMVersion::Prague)]
#[test_case(solx_utils::EVMVersion::Osaka)]
fn llvm_ir(evm_version: solx_utils::EVMVersion) -> anyhow::Result<()> {
    crate::common::setup()?;

    let evm_version = evm_version.to_string();
    let args = &[
        "--evm-version",
        evm_version.as_str(),
        "--llvm-ir",
        "--bin",
        crate::common::TEST_LLVM_IR_CONTRACT,
    ];

    let result = crate::cli::execute_solx(args)?;
    result.failure().stderr(predicate::str::contains(
        "EVM version is only allowed in Solidity mode",
    ));

    Ok(())
}

#[test]
fn standard_json() -> anyhow::Result<()> {
    crate::common::setup()?;

    let evm_version = solx_utils::EVMVersion::Cancun.to_string();
    let args = &[
        "--standard-json",
        crate::common::TEST_SOLIDITY_STANDARD_JSON,
        "--evm-version",
        evm_version.as_str(),
    ];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains(
        "EVM version must be passed via standard JSON input.",
    ));

    Ok(())
}

#[test_case(None, false)]
#[test_case(Some("cancun"), true)]
fn mcopy_follows_the_version(evm_version: Option<&str>, has_mcopy: bool) -> anyhow::Result<()> {
    crate::common::setup()?;

    // 0.8.24 defaults to shanghai and is the first version where cancun is selectable.
    let mut args = vec![
        "--solidity-version",
        "0.8.24",
        "--asm",
        crate::common::contract!("solidity/MemoryConcat.sol"),
    ];
    if let Some(evm_version) = evm_version {
        args.extend_from_slice(&["--evm-version", evm_version]);
    }

    let result = crate::cli::execute_solx(args.as_slice())?;
    let mcopy = predicate::str::contains("MCOPY");
    match has_mcopy {
        true => result.success().stdout(mcopy),
        false => result.success().stdout(mcopy.not()),
    };

    Ok(())
}

#[test_case("berlin", false)]
#[test_case("london", true)]
fn basefee_follows_the_version(evm_version: &str, is_available: bool) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--solidity-version",
        "0.8.7",
        "--evm-version",
        evm_version,
        "--asm",
        crate::common::contract!("solidity/BaseFee.sol"),
    ];

    let result = crate::cli::execute_solx(args)?;
    match is_available {
        true => result.success().stdout(predicate::str::contains("BASEFEE")),
        false => result.failure().stderr(predicate::str::contains(
            "This built-in was introduced in EVM target 'London'.",
        )),
    };

    Ok(())
}

#[test]
fn too_old() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--evm-version",
        "petersburg",
        "--bin",
        crate::common::TEST_SOLIDITY_CONTRACT,
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .failure()
        .stderr(predicate::str::contains("Unsupported EVM version"));

    Ok(())
}

#[test_case("0.8.23", "cancun")]
#[test_case("0.8.26", "prague")]
#[test_case("0.8.28", "osaka")]
fn not_selectable_at_the_solidity_version(
    solidity_version: &str,
    evm_version: &str,
) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--solidity-version",
        solidity_version,
        "--evm-version",
        evm_version,
        "--bin",
        crate::common::TEST_SOLIDITY_CONTRACT,
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .failure()
        .stderr(predicate::str::contains("is not selectable with Solidity"));

    Ok(())
}

#[test_case("0.8.24", "cancun")]
#[test_case("0.8.27", "prague")]
#[test_case("0.8.29", "osaka")]
fn newly_selectable_at_the_solidity_version(
    solidity_version: &str,
    evm_version: &str,
) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--solidity-version",
        solidity_version,
        "--evm-version",
        evm_version,
        "--bin",
        crate::common::TEST_SOLIDITY_CONTRACT,
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stdout(predicate::str::contains("Binary:\n"));

    Ok(())
}

#[test]
fn standard_json_too_old() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::standard_json!("evm_version_too_old.json"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains(
        "Standard JSON parsing: unknown variant",
    ));

    Ok(())
}
