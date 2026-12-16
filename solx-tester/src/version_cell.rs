//!
//! The version cell a tester run targets.
//!

use slang_solidity_v2::utils::LanguageVersion;

///
/// The (Solidity, EVM) version pair a tester run targets, one cell of the
/// version matrix. Empty without `--solidity-version` and `--evm-version`:
/// every test then picks the newest EVM version its constraints allow.
///
#[derive(Debug, Default, Clone)]
pub struct VersionCell {
    /// The Solidity version the sources are compiled as.
    solidity_version: Option<semver::Version>,
    /// The EVM version the bytecode targets. It is the requested one, or the
    /// default of `solidity_version` when only that is given.
    evm_version: Option<solx_utils::EVMVersion>,
}

/// The one-time initialization cell for the global variable.
static VERSION_CELL: once_cell::sync::OnceCell<VersionCell> = once_cell::sync::OnceCell::new();

impl VersionCell {
    ///
    /// A shortcut constructor with lazy initialization.
    ///
    /// Resolves the EVM version the way the compiler would.
    ///
    pub fn initialize(
        solidity_version: Option<semver::Version>,
        evm_version: Option<solx_utils::EVMVersion>,
    ) -> anyhow::Result<()> {
        let _ = VERSION_CELL.get_or_try_init(|| -> anyhow::Result<VersionCell> {
            let evm_version = match solidity_version.as_ref() {
                Some(version) => {
                    let language_version =
                        LanguageVersion::try_from(version.to_owned()).map_err(|_| {
                            anyhow::anyhow!("Solidity version {version} is not supported")
                        })?;
                    Some(solx_utils::EVMVersion::resolve(
                        evm_version,
                        language_version,
                    )?)
                }
                None => evm_version,
            };
            Ok(Self {
                solidity_version,
                evm_version,
            })
        })?;
        Ok(())
    }

    ///
    /// Returns the cell. It is empty unless it was initialized with versions.
    ///
    pub fn get() -> VersionCell {
        VERSION_CELL.get().cloned().unwrap_or_default()
    }

    ///
    /// Whether the run targets one cell of the version matrix.
    ///
    pub fn is_set(&self) -> bool {
        self.solidity_version.is_some() || self.evm_version.is_some()
    }

    ///
    /// The Solidity version the sources are compiled as.
    ///
    pub fn solidity_version(&self) -> Option<&semver::Version> {
        self.solidity_version.as_ref()
    }

    ///
    /// The EVM version the bytecode targets.
    ///
    pub fn evm_version(&self) -> Option<solx_utils::EVMVersion> {
        self.evm_version
    }
}

#[cfg(test)]
mod tests {
    use super::VersionCell;

    #[test]
    fn defaults_the_evm_version_of_the_solidity_version() {
        VersionCell::initialize(Some(semver::Version::new(0, 8, 17)), None)
            .expect("0.8.17 is supported");
        assert_eq!(
            VersionCell::get().evm_version(),
            Some(solx_utils::EVMVersion::London),
        );
    }
}
