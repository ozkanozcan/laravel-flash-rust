//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local.
//! The core ([`crate::Notifier`], [`crate::Message`]) never depends on it.

mod config;
mod provider;
mod request;
mod session;
#[cfg(feature = "minijinja")]
mod view;

pub use config::FlashConfig;
pub use provider::FlashServiceProvider;
pub use request::FlashRequest;
pub use session::{SessionNotifier, SessionStore, flash, pending};
