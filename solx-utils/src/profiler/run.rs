//!
//! Compiler pipeline profiler run.
//!

use std::time::Duration;
use std::time::Instant;

///
/// Compiler pipeline profiler run.
///
#[derive(Debug)]
pub struct Run {
    /// Start time.
    pub start_time: Instant,
    /// Recorded duration.
    pub duration: Option<Duration>,
    /// The spill area the code emission it times laid out, known only once the code is emitted.
    pub spill_area_size: Option<u64>,
}

impl Default for Run {
    fn default() -> Self {
        Run {
            start_time: Instant::now(),
            duration: None,
            spill_area_size: None,
        }
    }
}

impl Run {
    ///
    /// Records the duration of the run.
    ///
    pub fn finish(&mut self) {
        assert!(
            self.duration.is_none(),
            "Duration has already been recorded"
        );

        self.duration = Some(self.start_time.elapsed());
    }
}
