//!
//! `solx-tester` arguments.
//!

use std::path::PathBuf;

use clap::Parser;

use solx_benchmark_converter::OutputFormat;

use crate::workflow::Workflow;

///
/// `solx-tester` arguments passed through to the solx-tester binary.
///
#[derive(Parser)]
#[command(about = "Integration testing framework for solx", long_about = None)]
pub struct SolxTester {
    /// Enable verbose output.
    #[arg(short, long)]
    pub verbose: bool,

    /// Suppress terminal output.
    #[arg(short, long)]
    pub quiet: bool,

    /// Save all IRs produced by compilers to `./debug/` directory.
    #[arg(short = 'D', long)]
    pub debug: bool,

    /// Print the REVM trace to standard output.
    #[arg(long)]
    pub trace: bool,

    /// Filter by codegen: only run tests using the Yul IR pipeline.
    #[arg(long)]
    pub via_ir: bool,

    /// Filter by optimizer settings pattern (e.g., "M3B3", "M^B3").
    #[arg(short = 'O', long)]
    pub optimizer: Option<String>,

    /// Run only tests whose path contains the specified strings.
    #[arg(short, long)]
    pub path: Vec<String>,

    /// Run only tests from the specified groups.
    #[arg(short, long)]
    pub group: Vec<String>,

    /// Benchmark output path.
    #[arg(short, long)]
    pub benchmark: Option<PathBuf>,

    /// Benchmark output format: `json` or `xlsx`.
    #[arg(long = "benchmark-format", value_enum, ignore_case = true)]
    pub benchmark_format: Option<OutputFormat>,

    /// Number of threads for concurrent test execution.
    #[arg(short, long)]
    pub threads: Option<usize>,

    /// Path to the Solidity compiler executable (`slang`, `solx` or `solc`).
    #[arg(long)]
    pub solidity_compiler: Option<PathBuf>,

    /// Solidity version to compile the admitting tests as.
    #[arg(long)]
    pub solidity_version: Option<semver::Version>,

    /// EVM version to produce bytecode for and run REVM at.
    #[arg(long)]
    pub evm_version: Option<solx_utils::EVMVersion>,

    /// Workflow: `build` (compile only) or `run` (compile and run).
    #[arg(long, value_enum, ignore_case = true)]
    pub workflow: Option<Workflow>,

    /// Path to the default `solc` executables download configuration file.
    #[arg(long)]
    pub solc_bin_config_path: Option<PathBuf>,

    /// Set the `verify each` option in LLVM.
    #[arg(long)]
    pub llvm_verify_each: bool,

    /// Set the `debug logging` option in LLVM.
    #[arg(long)]
    pub llvm_debug_logging: bool,

    /// Path to the solx-tester binary (only used by solx-dev wrapper, ignored when running solx-tester directly).
    /// Honors CARGO_TARGET_DIR if set.
    #[arg(long, hide = true)]
    pub binary: Option<PathBuf>,
}
