//! Where the notifications wait for the next request, `SessionStore`.

use std::sync::{Arc, Mutex, PoisonError};

use crate::message::Message;

/// The session key `laracasts/flash` uses. The Laravel Rust integration stores the messages under it as well.
pub const SESSION_KEY: &str = "flash_notification";

/// Storage for flashed messages, the counterpart of `Laracasts\Flash\SessionStore`.
///
/// A store holds one list that lives for the current and the next request, like flash data in a session. The
/// [`Notifier`](crate::Notifier) writes through it; templates and handlers read from it.
pub trait Store {
    /// Replace the list flashed for the next request.
    fn flash(&self, messages: &[Message]);

    /// The messages flashed during the current request, which the next request will see.
    fn queued(&self) -> Vec<Message>;

    /// The messages a view shows now: those the previous request flashed, or those this request flashed.
    fn pending(&self) -> Vec<Message>;

    /// Remove every message, queued or pending.
    fn forget(&self);
}

#[derive(Debug, Default)]
struct State {
    messages: Vec<Message>,
    queued: bool,
}

/// A [`Store`] that keeps the messages in memory. It stands in for a session in tests and in programs without one.
///
/// Clones share the same state. [`next_request`](Self::next_request) ages the flash data the way a session does at
/// the end of a request.
#[derive(Debug, Clone, Default)]
pub struct MemoryStore {
    state: Arc<Mutex<State>>,
}

impl MemoryStore {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// End the current request: messages flashed during it stay for the next one, older messages are dropped.
    pub fn next_request(&self) {
        let mut state = self.state();

        if state.queued {
            state.queued = false;
        } else {
            state.messages.clear();
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Store for MemoryStore {
    fn flash(&self, messages: &[Message]) {
        let mut state = self.state();

        state.messages = messages.to_vec();
        state.queued = true;
    }

    fn queued(&self) -> Vec<Message> {
        let state = self.state();

        if state.queued {
            state.messages.clone()
        } else {
            Vec::new()
        }
    }

    fn pending(&self) -> Vec<Message> {
        self.state().messages.clone()
    }

    fn forget(&self) {
        let mut state = self.state();

        state.messages.clear();
        state.queued = false;
    }
}
