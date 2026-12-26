//!
//! The LLVM module build context.
//!

mod diagnostics;

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

use solx_utils::Profiler;

use self::diagnostics::Diagnostics;
use crate::attribute::Attribute;
use crate::codegen::build::Build as EVMBuild;
use crate::debug_config::OutputConfig;
use crate::optimizer::Optimizer;
use crate::optimizer::settings::Settings as OptimizerSettings;
use crate::target_machine::TargetMachine;

///
/// The LLVM module build context.
///
/// Owns the module from its translation to the emitted bytecode.
///
pub struct Context<'ctx> {
    /// The inner LLVM context.
    llvm: &'ctx inkwell::context::Context,
    /// The optimization tools.
    optimizer: Optimizer,
    /// The current module.
    module: inkwell::module::Module<'ctx>,
    /// The extra LLVM options.
    llvm_options: Vec<String>,
    /// The current contract code type, which can be deploy or runtime.
    code_segment: solx_utils::CodeSegment,
    /// The output configuration telling whether to dump the needed IRs.
    output_config: Option<OutputConfig>,
    /// Whether to capture LLVM IR for output.
    capture_llvm_ir: bool,
    /// The spill area LLVM reports to the handler of the inner context, boxed so that the
    /// handler's pointer stays valid when the context moves.
    diagnostics: Box<RefCell<Diagnostics>>,
}

impl<'ctx> Context<'ctx> {
    /// The named metadata holding each immutable's identifier followed by its offsets in the runtime
    /// code.
    const IMMUTABLES_METADATA: &'static str = "evm.immutables";

    ///
    /// Initializes a new LLVM context.
    ///
    pub fn new(
        llvm: &'ctx inkwell::context::Context,
        module: inkwell::module::Module<'ctx>,
        llvm_options: Vec<String>,
        code_segment: solx_utils::CodeSegment,
        optimizer: Optimizer,
        output_config: Option<OutputConfig>,
    ) -> Self {
        let diagnostics = Box::<RefCell<Diagnostics>>::default();
        llvm.set_evm_spill_area_handler(
            Diagnostics::record,
            std::ptr::from_ref(diagnostics.as_ref()).cast_mut().cast(),
        );
        Self {
            llvm,
            optimizer,
            module,
            llvm_options,
            code_segment,
            output_config,
            capture_llvm_ir: false,
            diagnostics,
        }
    }

    ///
    /// Builds the LLVM IR module, returning the build artifacts.
    ///
    pub fn build(
        &mut self,
        output_assembly: bool,
        output_bytecode: bool,
        output_debug_info: bool,
        is_size_fallback: bool,
        profiler: &mut Profiler,
    ) -> anyhow::Result<EVMBuild> {
        let contract_path = self.module.get_name().to_str().expect("Always valid");
        let optimizer_mode = self.optimizer.settings().to_string();

        let run_init_verify = profiler.start_evm_translation_unit(
            contract_path,
            self.code_segment,
            "InitVerify",
            optimizer_mode.as_str(),
        );
        let target_machine =
            TargetMachine::new(self.optimizer.settings(), self.llvm_options.as_slice())?;
        target_machine.set_target_data(&self.module);
        target_machine.set_asm_verbosity(true);

        if let Some(output_config) = self.output_config.as_ref() {
            output_config.dump_llvm_ir_unoptimized(
                contract_path,
                &self.module,
                is_size_fallback,
            )?;
        }
        // Capture unoptimized LLVM IR for output if requested and not writing to files
        let captured_llvm_ir_unoptimized = if self.capture_llvm_ir && self.output_config.is_none() {
            Some(self.module.print_to_string().to_string())
        } else {
            None
        };
        self.verify().map_err(|error| {
            anyhow::anyhow!(
                "{} code unoptimized LLVM IR verification: {error}",
                self.code_segment,
            )
        })?;
        run_init_verify.borrow_mut().finish();

        let needs_size_fallback = self.optimizer.settings() == &OptimizerSettings::cycles()
            && self.optimizer.settings().is_fallback_to_size_enabled();
        let module_size_fallback = needs_size_fallback.then(|| self.module.clone());

        let run_optimize_verify = profiler.start_evm_translation_unit(
            contract_path,
            self.code_segment,
            "OptimizeVerify",
            optimizer_mode.as_str(),
        );
        self.optimizer
            .run(&target_machine, &self.module)
            .map_err(|error| anyhow::anyhow!("{} code optimizing: {error}", self.code_segment))?;
        if let Some(output_config) = self.output_config.as_ref() {
            output_config.dump_llvm_ir_optimized(contract_path, &self.module, is_size_fallback)?;
        }
        // Capture optimized LLVM IR for output if requested and not writing to files
        let captured_llvm_ir = if self.capture_llvm_ir && self.output_config.is_none() {
            Some(self.module.print_to_string().to_string())
        } else {
            None
        };
        self.verify().map_err(|error| {
            anyhow::anyhow!(
                "{} code optimized LLVM IR verification: {error}",
                self.code_segment,
            )
        })?;
        run_optimize_verify.borrow_mut().finish();

        let assembly_buffer = if output_assembly
            || self
                .output_config
                .as_ref()
                .is_some_and(|output_config| output_config.output_assembly)
        {
            let run_emit_llvm_assembly = profiler.start_evm_translation_unit(
                contract_path,
                self.code_segment,
                "EmitLLVMAssembly",
                optimizer_mode.as_str(),
            );
            let module_assembly_emitter = self.module.clone();
            let assembly_buffer = target_machine
                .write_to_memory_buffer(
                    &module_assembly_emitter,
                    inkwell::targets::FileType::Assembly,
                )
                .map_err(|error| anyhow::anyhow!("assembly emitting: {error}"))?;
            if let Some(output_config) = self.output_config.as_ref() {
                let assembly_text = String::from_utf8_lossy(assembly_buffer.as_slice());
                output_config.dump_assembly(
                    contract_path,
                    assembly_text.as_ref(),
                    is_size_fallback,
                )?;
            }
            run_emit_llvm_assembly.borrow_mut().finish();

            // Emitting the code laid out the spill area, and memory-unsafe assembly
            // that leaves no memory for it fails the build here.
            let spill_area_size = self.take_spill_area_size()?;
            run_emit_llvm_assembly.borrow_mut().spill_area_size = Some(spill_area_size);
            Some(assembly_buffer)
        } else {
            None
        };
        let assembly = assembly_buffer
            .map(|assembly_buffer| String::from_utf8_lossy(assembly_buffer.as_slice()).to_string());

        if !output_bytecode && !output_debug_info {
            return Ok(EVMBuild::new(
                None,
                None,
                assembly,
                captured_llvm_ir_unoptimized,
                captured_llvm_ir,
                None,
                is_size_fallback,
                vec![],
            ));
        }

        let run_emit_bytecode = profiler.start_evm_translation_unit(
            contract_path,
            self.code_segment,
            "EmitBytecode",
            optimizer_mode.as_str(),
        );
        let (bytecode_buffer, debug_info_buffer) = if output_debug_info {
            target_machine
                .write_to_memory_buffer_with_debug_info(
                    &self.module,
                    inkwell::targets::FileType::Object,
                )
                .map(|(bytecode_buffer, debug_info_buffer)| {
                    (bytecode_buffer, Some(debug_info_buffer))
                })
        } else {
            target_machine
                .write_to_memory_buffer(&self.module, inkwell::targets::FileType::Object)
                .map(|bytecode_buffer| (bytecode_buffer, None))
        }
        .map_err(|error| anyhow::anyhow!("{} bytecode emitting: {error}", self.code_segment))?;
        run_emit_bytecode.borrow_mut().finish();

        // Emitting the code laid out the spill area, and memory-unsafe assembly
        // that leaves no memory for it fails the build here.
        let spill_area_size = self.take_spill_area_size()?;
        run_emit_bytecode.borrow_mut().spill_area_size = Some(spill_area_size);

        let immutables = match self.code_segment {
            solx_utils::CodeSegment::Deploy => None,
            solx_utils::CodeSegment::Runtime => Some(bytecode_buffer.get_immutables_evm()),
        };

        let mut warnings = Vec::with_capacity(1);
        let bytecode_size = bytecode_buffer.as_slice().len();
        if bytecode_size > self.code_segment.size_limit() {
            if needs_size_fallback {
                let mut size_fallback_settings = OptimizerSettings::size();
                size_fallback_settings.metadata_size = self.optimizer.settings().metadata_size;
                self.optimizer = Optimizer::new(size_fallback_settings);
                self.module = module_size_fallback
                    .expect("cloned when the settings enable the size fallback");
                for function in self.module.get_functions() {
                    self.set_size_attributes(function);
                }
                return self.build(
                    output_assembly,
                    output_bytecode,
                    output_debug_info,
                    true,
                    profiler,
                );
            } else {
                warnings.push(solx_utils::Warning::code_size(
                    self.code_segment,
                    bytecode_size,
                ))
            };
        }

        Ok(EVMBuild::new(
            Some(bytecode_buffer.as_slice().to_vec()),
            debug_info_buffer.map(|buffer| buffer.as_slice().to_vec()),
            assembly,
            captured_llvm_ir_unoptimized,
            captured_llvm_ir,
            immutables,
            is_size_fallback,
            warnings,
        ))
    }

    ///
    /// Verifies the current LLVM IR module.
    ///
    pub fn verify(&self) -> anyhow::Result<()> {
        self.module
            .verify()
            .map_err(|error| anyhow::anyhow!(error.to_string()))
    }

    ///
    /// Attaches the offsets the runtime code loads each immutable from, at which the deploy code
    /// stores it into the runtime code it returns.
    ///
    pub fn set_immutables(&mut self, immutables: &BTreeMap<String, BTreeSet<u64>>) {
        for (identifier, offsets) in immutables.iter() {
            let operands: Vec<inkwell::values::BasicMetadataValueEnum<'ctx>> =
                std::iter::once(self.llvm.metadata_string(identifier.as_str()).into())
                    .chain(
                        offsets
                            .iter()
                            .map(|offset| self.llvm.i64_type().const_int(*offset, false).into()),
                    )
                    .collect();
            self.module
                .add_global_metadata(
                    Self::IMMUTABLES_METADATA,
                    &self.llvm.metadata_node(operands.as_slice()),
                )
                .expect("a metadata node is a named metadata operand");
        }
    }

    ///
    /// Enables LLVM IR capture for output.
    ///
    pub fn set_capture_llvm_ir(&mut self, capture: bool) {
        self.capture_llvm_ir = capture;
    }

    ///
    /// Sets the size optimization attributes.
    ///
    fn set_size_attributes(&self, function: inkwell::values::FunctionValue<'ctx>) {
        for attribute in [Attribute::OptimizeForSize, Attribute::MinSize] {
            function.add_attribute(
                inkwell::attributes::AttributeLoc::Function,
                self.llvm.create_enum_attribute(attribute as u32, 0),
            );
        }
    }

    ///
    /// Takes the spill area size the code generation reported since the last call, failing if
    /// memory-unsafe assembly leaves no memory for it. The backend reports only a spill area that
    /// is not empty.
    ///
    fn take_spill_area_size(&self) -> anyhow::Result<u64> {
        let diagnostics = self.diagnostics.take();
        if diagnostics.is_memory_unsafe {
            anyhow::bail!(solx_utils::ERROR_UNSAFE_MEMORY_ASM_STACK_TOO_DEEP);
        }
        Ok(diagnostics.spill_area_size.unwrap_or_default())
    }
}

impl Drop for Context<'_> {
    fn drop(&mut self) {
        // The inner context outlives this one, so its handler must stop pointing at
        // `diagnostics`.
        self.llvm
            .set_evm_spill_area_handler(Diagnostics::record, std::ptr::null_mut());
    }
}
