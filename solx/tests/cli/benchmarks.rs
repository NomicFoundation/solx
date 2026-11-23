//!
//! CLI tests for the eponymous option.
//!

use predicates::prelude::*;
use tempfile::TempDir;
use test_case::test_case;

#[test]
fn default() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[crate::common::TEST_SOLIDITY_CONTRACT, "--benchmarks"];

    let result = crate::cli::execute_solx(args)?;

    result
        .success()
        .stdout(predicate::str::contains("Benchmarks").count(1))
        .stdout(predicate::str::contains("Compiler_CreateMLIRContext").not());

    Ok(())
}

#[test]
fn records_every_pipeline_stage() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        crate::common::TEST_SOLIDITY_CONTRACT,
        "--benchmarks",
        "--bin",
        "--ast-json",
    ];

    let result = crate::cli::execute_solx(args)?;

    result
        .success()
        .stdout(predicate::str::contains("Compiler_ReadInput").count(1))
        .stdout(predicate::str::contains("Slang_RunStandardJSON").count(1))
        .stdout(predicate::str::contains("Slang_ParseAndBind").count(1))
        .stdout(predicate::str::contains("Slang_SerializeAST:").count(1))
        .stdout(predicate::str::contains("Compiler_CreateMLIRContext").count(1))
        .stdout(predicate::str::contains("Compiler_EmitSol:").count(2))
        .stdout(predicate::str::is_match(r"Compiler_RunSolPasses:\S*\.sol:\w+: \d+us")?.count(2))
        .stdout(predicate::str::is_match(
            r"Compiler_RunSolPasses:\S*\.sol:\w+/[^:]+: \d+us",
        )?)
        .stdout(predicate::str::contains("/Rest: ").count(2))
        .stdout(predicate::str::contains("/Total: ").count(2))
        .stdout(predicate::str::contains("Compiler_MLIRToLLVMIR:").count(2))
        .stdout(predicate::str::contains("Compiler_BuildProject").count(1))
        .stdout(predicate::str::contains("Compiler_Compile").count(1))
        .stdout(predicate::str::contains("Compiler_Link").count(1))
        .stdout(predicate::str::contains("/InitVerify/").count(2))
        .stdout(predicate::str::contains("/OptimizeVerify/").count(2))
        .stdout(predicate::str::contains("/EmitBytecode/").count(2))
        .stdout(predicate::str::contains("/AssembleLink/").count(2))
        .stdout(predicate::str::contains(":deploy/ParseBitcode/").count(1))
        .stdout(predicate::str::contains(":runtime/ParseBitcode/").count(1))
        .stdout(predicate::str::contains(":deploy/WorkerRoundtrip/").count(1))
        .stdout(predicate::str::contains(":runtime/WorkerRoundtrip/").count(1))
        .stdout(predicate::str::contains("us\n"))
        .stdout(predicate::str::contains("ms").not());

    Ok(())
}

#[test]
fn records_spill_area() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        crate::common::contract!("solidity/StackTooDeepSpill.sol"),
        "--benchmarks",
        "--bin",
    ];

    let result = crate::cli::execute_solx(args)?;

    result.success().stdout(predicate::str::is_match(
        r":runtime/EmitBytecode/\w+/SpillArea\([1-9]\d*\): ",
    )?);

    Ok(())
}

#[test]
fn records_assemble_link_only_for_self_contained_objects() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        crate::common::contract!("solidity/LinkedMixedDeps.sol"),
        "--benchmarks",
        "--bin",
    ];

    let result = crate::cli::execute_solx(args)?;

    result
        .success()
        .stdout(predicate::str::contains("InnerContract:deploy/AssembleLink/").count(1))
        .stdout(predicate::str::contains("InnerContract:runtime/AssembleLink/").count(1))
        .stdout(predicate::str::contains("UpperContract:deploy/AssembleLink/").count(1))
        .stdout(predicate::str::contains("UpperContract:runtime/AssembleLink/").count(1))
        .stdout(predicate::str::contains("UpperLibrary:deploy/AssembleLink/").not())
        .stdout(predicate::str::contains("UpperLibrary:runtime/AssembleLink/").not());

    Ok(())
}

#[test]
fn records_runtime_assemble_link_when_constructor_creates_contract() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        crate::common::contract!("solidity/ConstructorCreation.sol"),
        "--benchmarks",
        "--bin",
        "--bin-runtime",
    ];

    let result = crate::cli::execute_solx(args)?;
    let assert = result
        .success()
        .stdout(predicate::str::contains("Parent:deploy/AssembleLink/").not())
        .stdout(predicate::str::contains("Parent:runtime/AssembleLink/").count(1));
    let stdout = String::from_utf8(assert.get_output().stdout.clone())?;
    let values = |header: &str| {
        stdout
            .lines()
            .zip(stdout.lines().skip(1))
            .filter(|(line, _)| *line == header)
            .map(|(_, value)| value)
            .collect::<Vec<_>>()
    };
    let [child_deploy, parent_deploy] = values("Binary:")[..] else {
        panic!("both contracts print their deploy code");
    };
    let [_, parent_runtime] = values("Binary of the runtime part:")[..] else {
        panic!("both contracts print their runtime code");
    };

    assert!(
        parent_deploy.contains(parent_runtime),
        "the deploy code embeds its runtime code"
    );
    assert!(
        parent_deploy.contains(child_deploy),
        "the deploy code embeds the contract its constructor creates"
    );

    Ok(())
}

#[test]
fn creates_no_mlir_context_without_objects() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        crate::common::contract!("solidity/Abstract.sol"),
        "--benchmarks",
        "--bin",
    ];

    let result = crate::cli::execute_solx(args)?;

    result
        .success()
        .stdout(predicate::str::contains("Slang_ParseAndBind").count(1))
        .stdout(predicate::str::contains("Compiler_CreateMLIRContext").not());

    Ok(())
}

#[test_case(crate::common::contract!("solidity/SimpleContract.sol"), "SimpleLibrary", "SimpleContract")]
#[test_case(crate::common::contract!("solidity/SimpleContractFirst.sol"), "SimpleContract", "SimpleLibrary")]
fn lists_objects_in_source_order(path: &str, first: &str, second: &str) -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[path, "--benchmarks", "--bin"];

    let result = crate::cli::execute_solx(args)?;
    let assert = result.success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone())?;

    let emission = |name: &str| {
        stdout
            .lines()
            .position(|line| {
                line.starts_with("Compiler_EmitSol:") && line.contains(&format!(".sol:{name}: "))
            })
            .expect("every object's deploy code is emitted")
    };
    assert!(
        emission(first) < emission(second),
        "the benchmarks of {path} come in declaration order, whichever object is scheduled first"
    );

    Ok(())
}

#[test]
fn standard_json() -> anyhow::Result<()> {
    crate::common::setup()?;

    let args = &[
        "--standard-json",
        crate::common::TEST_SOLIDITY_STANDARD_JSON,
        "--benchmarks",
    ];

    let result = crate::cli::execute_solx(args)?;
    result.success().stdout(predicate::str::contains(
        "Cannot output data outside of JSON in standard JSON mode.",
    ));

    Ok(())
}

#[test]
fn output_dir() -> anyhow::Result<()> {
    crate::common::setup()?;

    let output_directory = TempDir::with_prefix("solx_bench_output")?;

    let args = &[
        crate::common::TEST_SOLIDITY_CONTRACT,
        "--benchmarks",
        "--output-dir",
        output_directory.path().to_str().expect("Always valid"),
    ];

    let result = crate::cli::execute_solx(args)?;
    result
        .success()
        .stderr(predicate::str::contains("Compiler run successful"));

    Ok(())
}
