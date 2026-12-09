//!
//! EVM version param values.
//!

use std::str::FromStr;

use regex::Regex;

///
/// EVM version param values.
///
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum EVMVersion {
    /// Every supported version: not specified, bounded from below by an unsupported one that
    /// predates the Istanbul floor, or bounded from above by one after Osaka.
    #[default]
    Any,
    /// Equals specified.
    Equals(solx_utils::EVMVersion),
    /// Greater than specified.
    Greater(solx_utils::EVMVersion),
    /// Greater or equals than specified.
    GreaterEquals(solx_utils::EVMVersion),
    /// Lesser than specified.
    Lesser(solx_utils::EVMVersion),
    /// Lesser or equals than specified.
    LesserEquals(solx_utils::EVMVersion),
    /// No supported version: equal to an unsupported one, bounded from above by one that
    /// predates the Istanbul floor, or bounded from below by one after Osaka.
    Unsatisfiable,
}

impl EVMVersion {
    ///
    /// Checks whether the specified version matches the requirement.
    ///
    pub fn matches(&self, version: &solx_utils::EVMVersion) -> bool {
        match self {
            Self::Any => true,
            Self::Equals(inner) => version == inner,
            Self::Greater(inner) => version > inner,
            Self::GreaterEquals(inner) => version >= inner,
            Self::Lesser(inner) => version < inner,
            Self::LesserEquals(inner) => version <= inner,
            Self::Unsatisfiable => false,
        }
    }

    ///
    /// Returns the newest EVM version that matches the requirement, or `None` if no supported
    /// version does.
    ///
    pub fn newest_matching(&self) -> Option<solx_utils::EVMVersion> {
        solx_utils::EVMVersion::ALL
            .into_iter()
            .rev()
            .find(|version| self.matches(version))
    }
}

impl TryFrom<&str> for EVMVersion {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let regex = Regex::new(r"^(=|>|<|>=|<=)(@?\w+)$").expect("regex is compile-time constant");

        let captures = regex
            .captures(value)
            .ok_or_else(|| anyhow::anyhow!("Invalid EVM version description: {value}"))?;

        let symbol = captures
            .get(1)
            .expect("capture group 1 always present in matched pattern")
            .as_str();
        let version = captures
            .get(2)
            .expect("capture group 2 always present in matched pattern")
            .as_str();

        let is_future = solx_utils::EVMVersion::is_unsupported_future_fork(version);
        Ok(match (symbol, solx_utils::EVMVersion::from_str(version)) {
            (">" | ">=", Err(_)) if is_future => EVMVersion::Unsatisfiable,
            ("<" | "<=", Err(_)) if is_future => EVMVersion::Any,
            (">" | ">=", Err(_)) => EVMVersion::Any,
            ("=", Ok(version)) => EVMVersion::Equals(version),
            (">", Ok(version)) => EVMVersion::Greater(version),
            (">=", Ok(version)) => EVMVersion::GreaterEquals(version),
            ("<", Ok(version)) => EVMVersion::Lesser(version),
            ("<=", Ok(version)) => EVMVersion::LesserEquals(version),
            ("=" | "<" | "<=", Err(_)) => EVMVersion::Unsatisfiable,
            (symbol, _) => anyhow::bail!("Invalid symbol before EVM version: {symbol}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::EVMVersion;

    fn newest_matching(requirement: &str) -> Option<solx_utils::EVMVersion> {
        EVMVersion::try_from(requirement)
            .expect("requirement is well-formed")
            .newest_matching()
    }

    #[test]
    fn malformed_requirement_is_rejected() {
        assert!(EVMVersion::try_from("~cancun").is_err());
    }

    #[test]
    fn lower_bound_below_the_floor_resolves_to_osaka() {
        assert_eq!(
            newest_matching(">=byzantium"),
            Some(solx_utils::EVMVersion::Osaka)
        );
    }

    #[test]
    fn upper_bound_at_osaka_resolves_to_prague() {
        assert_eq!(
            newest_matching("<osaka"),
            Some(solx_utils::EVMVersion::Prague)
        );
    }

    #[test]
    fn equality_to_a_pre_cancun_version_resolves() {
        assert_eq!(
            newest_matching("=shanghai"),
            Some(solx_utils::EVMVersion::Shanghai)
        );
    }

    #[test]
    fn lower_bound_after_osaka_matches_nothing() {
        assert_eq!(newest_matching(">=amsterdam"), None);
    }

    #[test]
    fn equality_to_future_version_matches_nothing() {
        assert_eq!(newest_matching("=@future"), None);
    }

    #[test]
    fn upper_bound_after_osaka_resolves_to_osaka() {
        assert_eq!(
            newest_matching("<amsterdam"),
            Some(solx_utils::EVMVersion::Osaka)
        );
    }

    #[test]
    fn equality_to_a_below_floor_version_matches_nothing() {
        assert_eq!(newest_matching("=byzantium"), None);
    }

    #[test]
    fn upper_bound_below_the_floor_matches_nothing() {
        assert_eq!(newest_matching("<byzantium"), None);
    }
}
