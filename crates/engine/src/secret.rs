//! API key handling: the key never appears in `Debug`, `Display` or serialized output.

use std::fmt;

use zeroize::Zeroizing;

const REDACTED: &str = "[REDACTED]";

/// A provider API key.
///
/// `Debug` and `Display` print `[REDACTED]`, the type does not implement
/// `Serialize`, and the memory is zeroed on drop. The only way to read the
/// value is [`ApiKey::expose`].
#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey(Zeroizing<String>);

/// Why an API key could not be read from the environment.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ApiKeyError {
    /// The variable is not set or is not valid Unicode.
    #[error("environment variable {0} is not set")]
    Missing(String),
    /// The variable is set but empty.
    #[error("environment variable {0} is empty")]
    Empty(String),
}

impl ApiKey {
    /// Wraps a key. Surrounding whitespace is removed.
    pub fn new(key: impl Into<String>) -> Self {
        let key = Zeroizing::new(key.into());
        Self(Zeroizing::new(key.trim().to_owned()))
    }

    /// Reads the key from the environment variable called `var`.
    pub fn from_env(var: &str) -> Result<Self, ApiKeyError> {
        let value = std::env::var(var).map_err(|_| ApiKeyError::Missing(var.to_owned()))?;
        let key = Self::new(value);
        if key.0.is_empty() {
            return Err(ApiKeyError::Empty(var.to_owned()));
        }
        Ok(key)
    }

    /// The secret value. Use only to build the `Authorization` header.
    pub fn expose(&self) -> &str {
        &self.0
    }

    /// Replaces every occurrence of the key in `text` with `[REDACTED]`.
    pub(crate) fn scrub(&self, text: &str) -> String {
        if self.0.is_empty() {
            text.to_owned()
        } else {
            text.replace(self.0.as_str(), REDACTED)
        }
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ApiKey({REDACTED})")
    }
}

impl fmt::Display for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(REDACTED)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_and_display_are_redacted() {
        let key = ApiKey::new("sk-or-v1-supersecret");
        assert_eq!(format!("{key:?}"), "ApiKey([REDACTED])");
        assert_eq!(format!("{key}"), "[REDACTED]");
        assert!(!format!("{:#?}", Some(&key)).contains("supersecret"));
        assert_eq!(key.expose(), "sk-or-v1-supersecret");
    }

    #[test]
    fn scrub_removes_the_key_from_text() {
        let key = ApiKey::new(" sk-abc ");
        assert_eq!(
            key.scrub("bad key sk-abc given"),
            "bad key [REDACTED] given"
        );
    }

    #[test]
    fn from_env_reports_missing_variable() {
        let err = ApiKey::from_env("IW_TEST_SURELY_UNSET_VARIABLE").unwrap_err();
        assert_eq!(
            err,
            ApiKeyError::Missing("IW_TEST_SURELY_UNSET_VARIABLE".into())
        );
    }
}
