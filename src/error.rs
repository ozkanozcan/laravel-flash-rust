//! Typed errors.

/// Result type used across the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Everything that can go wrong.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// A style name is not `bootstrap3` or `bootstrap5`.
    #[error("Unknown flash style [{0}]. Use bootstrap3 or bootstrap5.")]
    UnknownStyle(String),
}
