//! The level of a message, which becomes the `alert-{level}` Bootstrap class.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The level of a [`Message`](crate::Message).
///
/// The four levels are the Bootstrap alert contexts. `laracasts/flash` takes any string as a level, so [`Custom`]
/// carries one for themes with their own `alert-*` classes. `error()` is [`Danger`](Level::Danger), as in the PHP
/// package.
///
/// [`Custom`]: Level::Custom
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub enum Level {
    /// `info`, the default level.
    #[default]
    Info,
    /// `success`.
    Success,
    /// `warning`.
    Warning,
    /// `danger`, what `error()` flashes.
    Danger,
    /// Any other level name, rendered as `alert-{name}`.
    Custom(String),
}

impl Level {
    /// The level name, as stored in the session and used in the CSS class.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Custom(name) => name,
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for Level {
    fn from(name: &str) -> Self {
        match name {
            "info" => Self::Info,
            "success" => Self::Success,
            "warning" => Self::Warning,
            "danger" => Self::Danger,
            other => Self::Custom(other.to_owned()),
        }
    }
}

impl From<String> for Level {
    fn from(name: String) -> Self {
        Self::from(name.as_str())
    }
}

impl Serialize for Level {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Level {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(Self::from)
    }
}
