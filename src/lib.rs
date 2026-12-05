//! Flash notifications for [Laravel Rust](https://laravel.com/rust), the counterpart of `laracasts/flash`.
//!
//! Flash `success`, `error`, `warning` and `info` messages, overlay modals and alerts that must be dismissed, chain
//! several of them in one request, and show them on the next page as Bootstrap markup.
//!
//! The crate has two layers:
//!
//! - The **core** ([`Message`], [`Level`], [`Notifier`], [`Store`], [`render`]) does not depend on any framework and
//!   compiles with `--no-default-features`.
//! - The **`laravel` feature** (on by default) adds the integration in [`integration`]: the
//!   [`FlashServiceProvider`], a session-backed store, the [`flash`] function and [`FlashRequest::flash`], and with
//!   the `minijinja` feature the `flash_message()` and `flash_messages()` view functions.
//!
//! ```
//! use laravel_flash::{HtmlOptions, Level, MemoryStore, Notifier, Store, render};
//!
//! let store = MemoryStore::new();
//! let mut flash = Notifier::new(store.clone());
//!
//! flash.success("Welcome Aboard!");
//! flash.message("Sorry! Please try again.").level(Level::Danger).important();
//!
//! // The next request shows both once, and then they are gone.
//! store.next_request();
//! let html = render(&store.pending(), &HtmlOptions::default());
//! assert!(html.contains(r#"class="alert alert-success""#));
//! assert!(html.contains("alert-danger alert-important"));
//!
//! store.next_request();
//! assert!(store.pending().is_empty());
//! ```

mod error;
mod level;
mod message;
mod notifier;
mod render;
mod store;

#[cfg(feature = "laravel")]
pub mod integration;

pub use error::{Error, Result};
pub use level::Level;
pub use message::{DEFAULT_OVERLAY_TITLE, Message};
pub use notifier::Notifier;
pub use render::{HtmlOptions, Style, escape, render};
pub use store::{MemoryStore, SESSION_KEY, Store};

#[cfg(feature = "laravel")]
pub use integration::{FlashConfig, FlashRequest, FlashServiceProvider, SessionNotifier, SessionStore, flash, pending};
