//! Error types for `laravel-rust-faker-core`.

use thiserror::Error;

/// Result alias for operations in `laravel-rust-faker-core`.
pub type Result<T> = std::result::Result<T, FakerError>;

/// Errors returned by [`Generator`](crate::Generator) and its providers.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum FakerError {
    /// The requested locale code is not supported by this build.
    #[error("unknown or unsupported locale `{locale}`")]
    UnknownLocale {
        /// The locale string that could not be resolved.
        locale: String,
    },

    /// The requested formatter name was not recognised.
    #[error("unknown format `{format}`")]
    UnknownFormat {
        /// The formatter name passed to [`Generator::format`](crate::Generator::format) or [`Generator::parse`](crate::Generator::parse).
        format: String,
    },

    /// Retry limit exceeded without finding a unique, valid, or suitably sized value
    /// (equivalent to PHP's `\OverflowException`).
    #[error("maximum retries of {max_retries} reached without finding a {kind} value")]
    Overflow {
        /// The retry cap that was reached.
        max_retries: usize,
        /// The category of search (`"unique"`, `"valid"`, `"real text"`, or `"catch phrase"`).
        kind: &'static str,
    },

    /// An argument fell outside its documented domain (equivalent to PHP's `\InvalidArgumentException` or `\LengthException`).
    #[error("{message}")]
    InvalidArgument {
        /// Human-readable description of the invalid argument.
        message: String,
    },

    /// An input pattern, repetition count, or nesting depth exceeded the configured safety bound.
    #[error("{context} exceeded safety limit of {limit} (got {actual})")]
    InputLimitExceeded {
        /// The maximum permitted size or count.
        limit: usize,
        /// The requested size or count.
        actual: usize,
        /// The operation that enforced the bound.
        context: &'static str,
    },

    /// The requested operation requires network access, which is intentionally disabled.
    #[error("network access is disabled for `{operation}`; use placeholder URLs instead")]
    NetworkDisabled {
        /// The operation that attempted network I/O.
        operation: &'static str,
    },

    /// An underlying filesystem I/O error (for example from [`Generator::file`](crate::Generator::file)).
    #[error("filesystem error: {0}")]
    Io(#[from] std::io::Error),
}

impl FakerError {
    /// Creates an [`FakerError::InvalidArgument`] from any displayable message.
    #[must_use]
    pub fn invalid_argument(message: impl Into<String>) -> Self {
        Self::InvalidArgument {
            message: message.into(),
        }
    }
}
