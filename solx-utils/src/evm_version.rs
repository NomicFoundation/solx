//!
//! EVM version.
//!

use std::str::FromStr;

use slang_solidity_v2::utils::EvmTarget;
use slang_solidity_v2::utils::LanguageVersion;

///
/// EVM version.
///
/// The variants are ordered chronologically, so `Ord` compares fork recency.
/// The floor is Istanbul, the default of solc 0.8.0.
///
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "camelCase")]
pub enum EVMVersion {
    /// The corresponding EVM version.
    #[serde(rename = "istanbul")]
    Istanbul,
    /// The corresponding EVM version.
    #[serde(rename = "berlin")]
    Berlin,
    /// The corresponding EVM version.
    #[serde(rename = "london")]
    London,
    /// The corresponding EVM version.
    #[serde(rename = "paris")]
    Paris,
    /// The corresponding EVM version.
    #[serde(rename = "shanghai")]
    Shanghai,
    /// The corresponding EVM version.
    #[serde(rename = "cancun")]
    Cancun,
    /// The corresponding EVM version.
    #[serde(rename = "prague")]
    Prague,
    /// The corresponding EVM version.
    #[serde(rename = "osaka")]
    Osaka,
}

impl FromStr for EVMVersion {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(match value {
            "istanbul" => Self::Istanbul,
            "berlin" => Self::Berlin,
            "london" => Self::London,
            "paris" => Self::Paris,
            "shanghai" => Self::Shanghai,
            "cancun" => Self::Cancun,
            "prague" => Self::Prague,
            "osaka" => Self::Osaka,
            _ => anyhow::bail!(
                "Unsupported EVM version: {value}. Supported ones are: {}",
                Self::ALL
                    .into_iter()
                    .map(|target| target.to_string())
                    .collect::<Vec<String>>()
                    .join(", ")
            ),
        })
    }
}

impl EVMVersion {
    /// All supported EVM versions, in chronological order.
    pub const ALL: [Self; 8] = [
        Self::Istanbul,
        Self::Berlin,
        Self::London,
        Self::Paris,
        Self::Shanghai,
        Self::Cancun,
        Self::Prague,
        Self::Osaka,
    ];

    /// The newest EVM version selectable at `language_version`: Slang's solc-verified upper
    /// bound, capped by order at the newest version the code generator supports.
    pub fn newest_selectable(language_version: LanguageVersion) -> Self {
        let bound = language_version.newest_selectable_evm_target();
        Self::ALL
            .into_iter()
            .rev()
            .find(|version| EvmTarget::from(*version) <= bound)
            .expect("the Istanbul floor is selectable at every supported Solidity version")
    }

    /// Picks the EVM version to compile at: the requested one, or solc's default for the
    /// language version.
    ///
    /// A requested version that solc at `language_version` would reject is an error. The lowest
    /// selectable version never moves in solc, so the only pair validation needed is against
    /// the upper bound.
    pub fn resolve(
        requested: Option<Self>,
        language_version: LanguageVersion,
    ) -> anyhow::Result<Self> {
        if let Some(requested) = requested {
            let newest = Self::newest_selectable(language_version);
            anyhow::ensure!(
                requested <= newest,
                "EVM version {requested} is not selectable with Solidity {}. The newest selectable EVM version is {newest}.",
                semver::Version::from(language_version),
            );
            return Ok(requested);
        }
        Self::try_from(language_version.default_evm_target())
            .map_err(|_| anyhow::anyhow!("solc 0.8 defaults never predate the Istanbul floor"))
    }

    /// Whether `name` names a fork newer than the newest supported version: a target Slang
    /// orders after it, or one Slang does not know, taken as future. The name arrives in
    /// solc's camel case, which capitalization maps onto Slang's pascal-case targets.
    pub fn is_unsupported_future_fork(name: &str) -> bool {
        let mut pascal_case = String::with_capacity(name.len());
        let mut characters = name.chars();
        pascal_case.extend(characters.next().map(|first| first.to_ascii_uppercase()));
        pascal_case.extend(characters);
        EvmTarget::try_from(pascal_case.as_str())
            .map(|target| target > EvmTarget::from(Self::Osaka))
            .unwrap_or(true)
    }

    /// Returns the Sol dialect `EvmVersionAttr` integer encoding.
    pub fn into_sol_dialect_identifier(self) -> u32 {
        match self {
            Self::Istanbul => 6,
            Self::Berlin => 7,
            Self::London => 8,
            Self::Paris => 9,
            Self::Shanghai => 10,
            Self::Cancun => 11,
            Self::Prague => 12,
            Self::Osaka => 13,
        }
    }
}

impl std::fmt::Display for EVMVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Istanbul => write!(f, "istanbul"),
            Self::Berlin => write!(f, "berlin"),
            Self::London => write!(f, "london"),
            Self::Paris => write!(f, "paris"),
            Self::Shanghai => write!(f, "shanghai"),
            Self::Cancun => write!(f, "cancun"),
            Self::Prague => write!(f, "prague"),
            Self::Osaka => write!(f, "osaka"),
        }
    }
}

impl From<EVMVersion> for EvmTarget {
    fn from(evm_version: EVMVersion) -> Self {
        match evm_version {
            EVMVersion::Istanbul => Self::Istanbul,
            EVMVersion::Berlin => Self::Berlin,
            EVMVersion::London => Self::London,
            EVMVersion::Paris => Self::Paris,
            EVMVersion::Shanghai => Self::Shanghai,
            EVMVersion::Cancun => Self::Cancun,
            EVMVersion::Prague => Self::Prague,
            EVMVersion::Osaka => Self::Osaka,
        }
    }
}

impl TryFrom<EvmTarget> for EVMVersion {
    type Error = anyhow::Error;

    fn try_from(evm_target: EvmTarget) -> Result<Self, Self::Error> {
        Ok(match evm_target {
            EvmTarget::Istanbul => Self::Istanbul,
            EvmTarget::Berlin => Self::Berlin,
            EvmTarget::London => Self::London,
            EvmTarget::Paris => Self::Paris,
            EvmTarget::Shanghai => Self::Shanghai,
            EvmTarget::Cancun => Self::Cancun,
            EvmTarget::Prague => Self::Prague,
            EvmTarget::Osaka => Self::Osaka,
            _ => anyhow::bail!("Unsupported EVM version: {evm_target}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::EVMVersion;
    use slang_solidity_v2::utils::EvmTarget;
    use slang_solidity_v2::utils::LanguageVersion;

    #[test]
    fn conversions_round_trip() {
        for version in EVMVersion::ALL {
            assert_eq!(
                EVMVersion::try_from(EvmTarget::from(version)).expect("round trip"),
                version,
            );
        }
    }

    #[test]
    fn ordering_agrees_with_slang() {
        for pair in EVMVersion::ALL.windows(2) {
            assert!(EvmTarget::from(pair[0]) < EvmTarget::from(pair[1]));
        }
    }

    #[test]
    fn newest_selectable_caps_at_osaka() {
        assert_eq!(
            EVMVersion::newest_selectable(LanguageVersion::LATEST),
            EVMVersion::Osaka,
        );
    }

    #[test]
    fn resolve_rejects_a_version_above_the_bound() {
        let language_version =
            LanguageVersion::try_from(semver::Version::new(0, 8, 20)).expect("supported");
        assert!(EVMVersion::resolve(Some(EVMVersion::Cancun), language_version).is_err());
        assert_eq!(
            EVMVersion::resolve(Some(EVMVersion::Shanghai), language_version).expect("selectable"),
            EVMVersion::Shanghai,
        );
    }

    #[test]
    fn resolve_defaults_to_the_language_version_target() {
        let language_version =
            LanguageVersion::try_from(semver::Version::new(0, 8, 0)).expect("supported");
        assert_eq!(
            EVMVersion::resolve(None, language_version).expect("defaulted"),
            EVMVersion::Istanbul,
        );
    }
}
