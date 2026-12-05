//! The message object, `Laracasts\Flash\Message` and `OverlayMessage`.

use serde::{Deserialize, Serialize};

use crate::level::Level;

/// The title of an overlay when none is given, as in `OverlayMessage`.
pub const DEFAULT_OVERLAY_TITLE: &str = "Notice";

/// One flash notification.
///
/// The fields are those of the PHP object: `message`, `level`, `title`, `important` and `overlay`. The stored form is
/// JSON with the same names, so a message flashed by this crate can be read by a template or a script as is.
///
/// `html` is an addition: the PHP view prints the message unescaped (`{!! !!}`), so a message may carry markup. Here
/// the message is escaped unless [`as_html`](Self::as_html) marks it as trusted markup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    /// The body of the message.
    pub message: String,
    /// The level, `info` by default.
    #[serde(default)]
    pub level: Level,
    /// The title of an overlay. `None` for an ordinary alert.
    #[serde(default)]
    pub title: Option<String>,
    /// Whether the alert gets a close button and stays until it is dismissed.
    #[serde(default)]
    pub important: bool,
    /// Whether the message is shown as a modal.
    #[serde(default)]
    pub overlay: bool,
    /// Whether `message` is trusted HTML that is printed as it is. Off unless you call [`as_html`](Self::as_html).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub html: bool,
}

impl Message {
    /// An `info` message.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            level: Level::Info,
            title: None,
            important: false,
            overlay: false,
            html: false,
        }
    }

    /// An overlay message with a title, `OverlayMessage`. An empty title becomes `Notice`.
    #[must_use]
    pub fn overlay(message: impl Into<String>, title: impl Into<String>) -> Self {
        Self::new(message).as_overlay(title)
    }

    /// Set the level.
    #[must_use]
    pub fn with_level(mut self, level: impl Into<Level>) -> Self {
        self.level = level.into();
        self
    }

    /// Set the title.
    #[must_use]
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Add a close button to the alert, `important()`.
    #[must_use]
    pub fn important(mut self) -> Self {
        self.important = true;
        self
    }

    /// Show the message as an overlay modal with a title. An empty title becomes `Notice`.
    #[must_use]
    pub fn as_overlay(mut self, title: impl Into<String>) -> Self {
        let title = title.into();

        self.overlay = true;
        self.title = Some(if title.is_empty() {
            DEFAULT_OVERLAY_TITLE.to_owned()
        } else {
            title
        });
        self
    }

    /// Mark the message as trusted HTML, printed without escaping. Never use it for user input.
    #[must_use]
    pub fn as_html(mut self) -> Self {
        self.html = true;
        self
    }

    /// The title of an overlay, `Notice` when it has none.
    #[must_use]
    pub fn overlay_title(&self) -> &str {
        self.title
            .as_deref()
            .filter(|title| !title.is_empty())
            .unwrap_or(DEFAULT_OVERLAY_TITLE)
    }
}
