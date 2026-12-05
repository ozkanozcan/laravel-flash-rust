//! Rendering messages to HTML, the `flash::message` and `flash::modal` views.

use std::fmt::Write as _;
use std::str::FromStr;

use crate::error::Error;
use crate::message::Message;

/// The CSS framework version the markup targets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Style {
    /// The markup of the PHP package's views: `close` and `data-dismiss`. The default.
    #[default]
    Bootstrap3,
    /// Bootstrap 4 and 5: `btn-close`, `data-bs-dismiss`, `alert-dismissible`.
    Bootstrap5,
}

impl Style {
    /// The name used in `FLASH_STYLE`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bootstrap3 => "bootstrap3",
            Self::Bootstrap5 => "bootstrap5",
        }
    }
}

impl FromStr for Style {
    type Err = Error;

    fn from_str(name: &str) -> Result<Self, Error> {
        match name.trim().to_ascii_lowercase().as_str() {
            "bootstrap3" => Ok(Self::Bootstrap3),
            "bootstrap5" => Ok(Self::Bootstrap5),
            _ => Err(Error::UnknownStyle(name.to_owned())),
        }
    }
}

/// How messages are rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HtmlOptions {
    /// The markup flavor.
    pub style: Style,
    /// The extra class of the modal, `flash-modal` in the PHP view.
    pub modal_class: String,
}

impl HtmlOptions {
    /// Options for a style, with the `flash-modal` class.
    #[must_use]
    pub fn new(style: Style) -> Self {
        Self {
            style,
            modal_class: "flash-modal".to_owned(),
        }
    }
}

impl Default for HtmlOptions {
    fn default() -> Self {
        Self::new(Style::default())
    }
}

/// Escape text for HTML content and double-quoted attributes.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());

    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            other => escaped.push(other),
        }
    }

    escaped
}

/// Render messages one after the other, what `@include('flash::message')` prints. An empty list gives an empty
/// string.
#[must_use]
pub fn render(messages: &[Message], options: &HtmlOptions) -> String {
    messages
        .iter()
        .map(|message| message.html(options))
        .collect::<Vec<_>>()
        .join("\n")
}

impl Message {
    /// The HTML of this message: an alert, or the modal for an overlay.
    ///
    /// The message, the title and the level are escaped, except a message marked with
    /// [`as_html`](Message::as_html).
    #[must_use]
    pub fn html(&self, options: &HtmlOptions) -> String {
        let body = if self.html {
            self.message.clone()
        } else {
            escape(&self.message)
        };

        if self.overlay {
            modal(&escape(self.overlay_title()), &body, options)
        } else {
            alert(self, &body, options.style)
        }
    }
}

fn alert(message: &Message, body: &str, style: Style) -> String {
    let mut class = format!("alert alert-{}", escape(message.level.as_str()));

    if message.important {
        class.push_str(" alert-important");

        if style == Style::Bootstrap5 {
            class.push_str(" alert-dismissible fade show");
        }
    }

    let mut html = format!(r#"<div class="{class}" role="alert">"#);

    if message.important {
        match style {
            Style::Bootstrap3 => html.push_str(
                r#"<button type="button" class="close" data-dismiss="alert" aria-hidden="true">&times;</button>"#,
            ),
            Style::Bootstrap5 => {}
        }
    }

    html.push_str(body);

    if message.important && style == Style::Bootstrap5 {
        html.push_str(
            r#"<button type="button" class="btn-close" data-bs-dismiss="alert" aria-label="Close"></button>"#,
        );
    }

    html.push_str("</div>");

    html
}

fn modal(title: &str, body: &str, options: &HtmlOptions) -> String {
    let class = if options.modal_class.is_empty() {
        String::new()
    } else {
        format!(" {}", escape(&options.modal_class))
    };

    let mut html = format!(
        r#"<div id="flash-overlay-modal" class="modal fade{class}"><div class="modal-dialog"><div class="modal-content">"#
    );

    match options.style {
        Style::Bootstrap3 => {
            let _ = write!(
                html,
                r#"<div class="modal-header"><button type="button" class="close" data-dismiss="modal" aria-hidden="true">&times;</button><h4 class="modal-title">{title}</h4></div>"#
            );
            let _ = write!(html, r#"<div class="modal-body"><p>{body}</p></div>"#);
            html.push_str(
                r#"<div class="modal-footer"><button type="button" class="btn btn-default" data-dismiss="modal">Close</button></div>"#,
            );
        }
        Style::Bootstrap5 => {
            let _ = write!(
                html,
                r#"<div class="modal-header"><h5 class="modal-title">{title}</h5><button type="button" class="btn-close" data-bs-dismiss="modal" aria-label="Close"></button></div>"#
            );
            let _ = write!(html, r#"<div class="modal-body"><p>{body}</p></div>"#);
            html.push_str(
                r#"<div class="modal-footer"><button type="button" class="btn btn-secondary" data-bs-dismiss="modal">Close</button></div>"#,
            );
        }
    }

    html.push_str("</div></div></div>");

    html
}
