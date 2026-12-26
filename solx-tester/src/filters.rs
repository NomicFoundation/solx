//!
//! `solx` tester filters.
//!

use std::collections::HashSet;

use crate::compilers::mode::Mode;
use crate::compilers::mode::imode::IMode;

///
/// `solx` tester filters.
///
#[derive(Debug)]
pub struct Filters<'a> {
    /// The path filters.
    path_filters: HashSet<&'a str>,
    /// Filter for via-ir mode only (Yul IR pipeline).
    via_ir: bool,
    /// Filter for optimizer settings pattern.
    optimizer: Option<String>,
    /// The group filters.
    group_filters: HashSet<String>,
}

impl<'a> Filters<'a> {
    ///
    /// A shortcut constructor.
    ///
    pub fn new(
        path_filters: HashSet<&'a str>,
        via_ir: bool,
        optimizer: Option<String>,
        group_filters: Vec<String>,
    ) -> Self {
        Self {
            path_filters,
            via_ir,
            optimizer,
            group_filters: group_filters.into_iter().collect(),
        }
    }

    ///
    /// Check if the test path is compatible with the filters.
    ///
    pub fn check_test_path(&self, path: &str) -> bool {
        if self.path_filters.is_empty() {
            return true;
        }

        self.path_filters
            .iter()
            .any(|filter| path.contains(&filter[..filter.find("::").unwrap_or(filter.len())]))
    }

    ///
    /// Check if the test case path is compatible with the filters.
    ///
    pub fn check_case_path(&self, path: &str) -> bool {
        self.path_filters.is_empty() || self.path_filters.iter().any(|filter| path.contains(filter))
    }

    ///
    /// Check if the mode is compatible with the filters.
    ///
    pub fn check_mode(&self, mode: &Mode) -> bool {
        // Check via-ir filter
        if self.via_ir
            && let Some(codegen) = mode.codegen()
            && codegen != "Y"
        {
            return false;
        }

        // Check optimizer filter
        if let Some(ref optimizer_filter) = self.optimizer
            && !mode.check_optimizer_filter(optimizer_filter)
        {
            return false;
        }

        true
    }

    ///
    /// Check if the test group is compatible with the filters.
    ///
    pub fn check_group(&self, group: &Option<String>) -> bool {
        if self.group_filters.is_empty() {
            return true;
        }

        if let Some(group) = group {
            self.group_filters.contains(group)
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::Filters;

    #[test]
    fn includes_only_requested_groups() {
        let filters = Filters::new(
            HashSet::new(),
            false,
            None,
            vec!["Real life".to_owned(), "Precompiles".to_owned()],
        );

        assert!(filters.check_group(&Some("Real life".to_owned())));
        assert!(filters.check_group(&Some("Precompiles".to_owned())));
        assert!(!filters.check_group(&Some("Other".to_owned())));
        assert!(!filters.check_group(&None));
    }

    #[test]
    fn accepts_all_tests_without_a_group_filter() {
        let filters = Filters::new(HashSet::new(), false, None, Vec::new());

        assert!(filters.check_group(&Some("Real life".to_owned())));
        assert!(filters.check_group(&None));
    }
}
