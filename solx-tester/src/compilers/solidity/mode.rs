//!
//! Unified Solidity mode for all toolchains.
//!

use solx_solc_test_adapter::ABIEncoderV1Only;
use solx_solc_test_adapter::CompileViaYul;
use solx_solc_test_adapter::Params;

use crate::compilers::mode::Mode as ModeWrapper;
use crate::compilers::mode::imode::IMode;
use crate::compilers::mode::llvm_options::LLVMOptions;
use crate::compilers::solidity::slang_ast::SlangAst;

///
/// Unified Solidity mode for all toolchains.
///
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Mode {
    /// The Solidity compiler version.
    pub solc_version: semver::Version,
    /// The Solidity version requested for the run, which the sources are compiled as and
    /// filtered against.
    pub requested_solidity_version: Option<semver::Version>,
    /// Whether to enable the Yul IR path (true) or EVMLA path (false).
    pub via_ir: bool,
    /// The LLVM optimizer settings (used by solx toolchain).
    pub llvm_optimizer_settings: Option<solx_codegen_evm::OptimizerSettings>,
    /// Whether to run the solc optimizer (used by solc toolchain).
    pub solc_optimize: Option<bool>,
}

impl Mode {
    ///
    /// Creates a new mode for the solx toolchain.
    ///
    pub fn new_solx(
        solc_version: semver::Version,
        requested_solidity_version: Option<semver::Version>,
        via_ir: bool,
        mut llvm_optimizer_settings: solx_codegen_evm::OptimizerSettings,
    ) -> Self {
        let llvm_options = LLVMOptions::get();
        llvm_optimizer_settings.is_verify_each_enabled = llvm_options.is_verify_each_enabled();
        llvm_optimizer_settings.is_debug_logging_enabled = llvm_options.is_debug_logging_enabled();

        Self {
            solc_version,
            requested_solidity_version,
            via_ir,
            llvm_optimizer_settings: Some(llvm_optimizer_settings),
            solc_optimize: None,
        }
    }

    ///
    /// Creates a new mode for the solc toolchain.
    ///
    pub fn new_solc(solc_version: semver::Version, via_ir: bool, solc_optimize: bool) -> Self {
        Self {
            solc_version,
            requested_solidity_version: None,
            via_ir,
            llvm_optimizer_settings: None,
            solc_optimize: Some(solc_optimize),
        }
    }

    ///
    /// Unwrap mode.
    ///
    /// # Panics
    ///
    /// Will panic if the inner is non-Solidity mode.
    ///
    pub fn unwrap(mode: &ModeWrapper) -> &Self {
        match mode {
            ModeWrapper::Solidity(mode) => mode,
            _ => panic!("Non-Solidity mode"),
        }
    }

    ///
    /// The Solidity version the sources are compiled as: the requested one, or the
    /// compiler's own.
    ///
    pub fn solidity_version(&self) -> &semver::Version {
        self.requested_solidity_version
            .as_ref()
            .unwrap_or(&self.solc_version)
    }

    ///
    /// Checks if the mode is compatible with the source code pragmas. Tests pinned to
    /// `pragma abicoder v1` are incompatible.
    ///
    pub fn check_pragmas(&self, sources: &[(String, String)]) -> bool {
        if SlangAst::parse(sources).is_abi_encoder_v1_pinned() {
            return false;
        }

        // Pre-release is stripped since solc pragmas know no pre-release:
        // `>=0.8.0` must match a `0.8.39-develop` compiler.
        let solidity_version = self.solidity_version();
        let version = semver::Version::new(
            solidity_version.major,
            solidity_version.minor,
            solidity_version.patch,
        );
        SlangAst::admits(sources, &version)
    }

    ///
    /// Checks if the mode is compatible with the Ethereum tests params.
    ///
    pub fn check_ethereum_tests_params(&self, params: &Params) -> bool {
        if params.abi_encoder_v1_only == ABIEncoderV1Only::True {
            return false;
        }
        if params.evm_version.newest_matching().is_none() {
            return false;
        }
        if self.via_ir {
            params.compile_via_yul != CompileViaYul::False
                && params.abi_encoder_v1_only != ABIEncoderV1Only::True
        } else {
            params.compile_via_yul != CompileViaYul::True
        }
    }

    ///
    /// Returns whether this is a solx toolchain mode.
    ///
    pub fn is_solx(&self) -> bool {
        self.llvm_optimizer_settings.is_some()
    }
}

impl IMode for Mode {
    fn optimizations(&self) -> Option<String> {
        self.llvm_optimizer_settings
            .as_ref()
            .map(|settings| format!("{settings}"))
    }

    fn codegen(&self) -> Option<String> {
        Some((if self.via_ir { "Y" } else { "E" }).to_string())
    }

    fn version(&self) -> Option<String> {
        Some(self.solc_version.to_string())
    }
}
