//!
//! `solc --standard-json` output error.
//!

pub mod collectable;
pub mod secondary_source_location;
pub mod source_location;

use std::collections::BTreeMap;

use crate::input::source::Source as InputSource;

use self::secondary_source_location::SecondarySourceLocation;
use self::source_location::SourceLocation;

///
/// `solc --standard-json` output error.
///
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Error {
    /// The component type.
    pub component: String,
    /// The `solc` numeric error code, which tools such as forge parse as a number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    /// A Slang diagnostic code such as `syntax/unexpected-terminal`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slang_error_code: Option<String>,
    /// The formatted error message.
    pub formatted_message: String,
    /// The non-formatted error message.
    pub message: String,
    /// The error severity.
    pub severity: String,
    /// The error location data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_location: Option<SourceLocation>,
    /// The error secondary location data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_source_location: Option<SecondarySourceLocation>,
    /// The error type.
    pub r#type: String,
}

impl Error {
    ///
    /// A shortcut constructor.
    ///
    pub fn new<S>(
        path: Option<&str>,
        r#type: &str,
        error_code: Option<&str>,
        slang_error_code: Option<&str>,
        message: S,
        source_location: Option<SourceLocation>,
        sources: Option<&BTreeMap<String, InputSource>>,
    ) -> Self
    where
        S: std::fmt::Display,
    {
        let message = message.to_string();

        let message_trimmed = message.trim();
        let mut formatted_message = if message_trimmed.starts_with(r#type) {
            message_trimmed.to_owned()
        } else {
            format!("{type}: {message_trimmed}")
        };
        formatted_message.push('\n');
        if let Some(source_location) = source_location.as_ref() {
            let path = path.unwrap_or(source_location.file.as_str());
            let source = sources
                .and_then(|sources| sources.get(path))
                .and_then(|source| source.content().zip(source.line_index()));
            let mapped_location = solx_utils::DebugInfoMappedLocation::from_solc_location(
                path.to_owned(),
                source_location.start,
                source_location.end,
                source,
            );
            formatted_message.push_str(mapped_location.to_string().as_str());
            formatted_message.push('\n');
        }

        Self {
            component: "general".to_owned(),
            error_code: error_code.map(str::to_owned),
            slang_error_code: slang_error_code.map(str::to_owned),
            formatted_message,
            message,
            severity: r#type.to_lowercase(),
            source_location,
            secondary_source_location: None,
            r#type: r#type.to_owned(),
        }
    }

    ///
    /// Creates a new simple error
    ///
    pub fn new_error<S>(message: S) -> Self
    where
        S: std::fmt::Display,
    {
        Self::new_error_with_data(None, message, None, None)
    }

    ///
    /// Creates a new simple warning.
    ///
    pub fn new_warning<S>(message: S) -> Self
    where
        S: std::fmt::Display,
    {
        Self::new_warning_with_data(None, None, message, None, None)
    }

    ///
    /// Reports a failed read as an `IOError` when no URL resolves.
    ///
    pub fn new_url_error(url: &str, error: &anyhow::Error) -> Self {
        Self::new_url_message(url, error, "IOError", "error")
    }

    ///
    /// Reports a failed read as a warning when a later URL resolves.
    ///
    pub fn new_url_warning(url: &str, error: &anyhow::Error) -> Self {
        Self::new_url_message(url, error, "Warning", "warning")
    }

    ///
    /// Creates a new simple error with a contract data.
    ///
    pub fn new_error_contract<S>(path: Option<&str>, message: S) -> Self
    where
        S: std::fmt::Display,
    {
        let source_location = path.map(|path| {
            SourceLocation::new(
                path.to_owned(),
                SourceLocation::UNKNOWN_OFFSET,
                SourceLocation::UNKNOWN_OFFSET,
            )
        });
        Self::new_error_with_data(path, message, source_location, None)
    }

    ///
    /// Creates a new error with optional code location.
    ///
    pub fn new_error_with_data<S>(
        path: Option<&str>,
        message: S,
        source_location: Option<SourceLocation>,
        sources: Option<&BTreeMap<String, InputSource>>,
    ) -> Self
    where
        S: std::fmt::Display,
    {
        Self::new(path, "Error", None, None, message, source_location, sources)
    }

    ///
    /// Creates a new warning with optional code location and error code.
    ///
    pub fn new_warning_with_data<S>(
        path: Option<&str>,
        error_code: Option<&str>,
        message: S,
        source_location: Option<SourceLocation>,
        sources: Option<&BTreeMap<String, InputSource>>,
    ) -> Self
    where
        S: std::fmt::Display,
    {
        Self::new(
            path,
            "Warning",
            error_code,
            None,
            message,
            source_location,
            sources,
        )
    }

    ///
    /// Creates a new error from a Slang diagnostic.
    ///
    pub fn new_slang_error<S>(
        path: Option<&str>,
        slang_error_code: &str,
        message: S,
        source_location: Option<SourceLocation>,
        sources: Option<&BTreeMap<String, InputSource>>,
    ) -> Self
    where
        S: std::fmt::Display,
    {
        Self::new(
            path,
            "Error",
            None,
            Some(slang_error_code),
            message,
            source_location,
            sources,
        )
    }

    ///
    /// Creates a new warning from a Slang diagnostic.
    ///
    pub fn new_slang_warning<S>(
        path: Option<&str>,
        slang_error_code: &str,
        message: S,
        source_location: Option<SourceLocation>,
        sources: Option<&BTreeMap<String, InputSource>>,
    ) -> Self
    where
        S: std::fmt::Display,
    {
        Self::new(
            path,
            "Warning",
            None,
            Some(slang_error_code),
            message,
            source_location,
            sources,
        )
    }

    ///
    /// Preserves the supplied URL and uses solc's not-found text across platforms.
    ///
    fn new_url_message(url: &str, error: &anyhow::Error, r#type: &str, severity: &str) -> Self {
        let cause = error.root_cause();
        let reason = match cause.downcast_ref::<std::io::Error>() {
            Some(error) if error.kind() == std::io::ErrorKind::NotFound => {
                "File not found. Searched the following locations: \"\".".to_owned()
            }
            _ => cause.to_string(),
        };
        let message = format!("Cannot import url (\"{url}\"): {reason}");
        Self {
            component: "general".to_owned(),
            error_code: None,
            slang_error_code: None,
            formatted_message: message.clone(),
            message,
            severity: severity.to_owned(),
            source_location: None,
            secondary_source_location: None,
            r#type: r#type.to_owned(),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.formatted_message)
    }
}
