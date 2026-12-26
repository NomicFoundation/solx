//!
//! The spill area LLVM reports while it generates the code.
//!

use std::cell::RefCell;

use inkwell::llvm_sys::prelude::LLVMDiagnosticInfoRef;
use inkwell::support::error_handling::DiagnosticInfo;

///
/// The spill area LLVM reports while it generates the code.
///
#[derive(Debug, Default)]
pub struct Diagnostics {
    /// Size of the spill area the code generation laid out.
    pub spill_area_size: Option<u64>,
    /// Whether memory-unsafe assembly leaves no memory for the spill area.
    pub is_memory_unsafe: bool,
}

impl Diagnostics {
    ///
    /// Records the spill area diagnostic in the `RefCell<Diagnostics>` that `diagnostics` points
    /// to.
    ///
    /// LLVM calls it only for the spill area, with a null pointer once the `Context` that
    /// collects it is dropped, and handles every other diagnostic itself, exiting on an error.
    ///
    pub extern "C" fn record(
        diagnostic_info: LLVMDiagnosticInfoRef,
        diagnostics: *mut std::ffi::c_void,
    ) {
        let Some(diagnostics) = (unsafe { diagnostics.cast::<RefCell<Self>>().as_ref() }) else {
            return;
        };
        let diagnostic_info = unsafe { DiagnosticInfo::new(diagnostic_info) };
        let mut diagnostics = diagnostics.borrow_mut();
        diagnostics.spill_area_size = diagnostic_info.get_evm_spill_area_size();
        // A spill area is an error only without memoryguard, which memory-unsafe assembly removes.
        diagnostics.is_memory_unsafe = diagnostic_info.severity_is_error();
    }
}
