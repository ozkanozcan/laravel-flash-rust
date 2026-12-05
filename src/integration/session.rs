use ::laravel::session::Session;

use crate::message::Message;
use crate::notifier::Notifier;
use crate::store::{SESSION_KEY, Store};

/// Flash messages kept in the request's session under the `flash_notification` key, `LaravelSessionStore`.
///
/// The list is session flash data: it is there for the rest of the current request and the whole next one, and then
/// the framework removes it. Nothing has to be cleared by hand.
#[derive(Debug, Clone)]
pub struct SessionStore {
    session: Session,
}

impl SessionStore {
    /// A store over the session of a request.
    #[must_use]
    pub fn new(session: Session) -> Self {
        Self { session }
    }
}

impl Store for SessionStore {
    fn flash(&self, messages: &[Message]) {
        self.session.flash(SESSION_KEY, messages);
    }

    fn queued(&self) -> Vec<Message> {
        let queued = self
            .session
            .get::<Vec<String>>("_flash.new")
            .is_some_and(|keys| keys.iter().any(|key| key == SESSION_KEY));

        if queued { self.pending() } else { Vec::new() }
    }

    fn pending(&self) -> Vec<Message> {
        self.session.get(SESSION_KEY).unwrap_or_default()
    }

    fn forget(&self) {
        self.session.forget(SESSION_KEY);
    }
}

/// A [`Notifier`] over a [`SessionStore`].
pub type SessionNotifier = Notifier<SessionStore>;

/// The notifier of a session, the `flash()` helper.
///
/// ```ignore
/// async fn store(request: Request) -> laravel::Result<Redirect> {
///     flash(request.session()?).success("Welcome Aboard!");
///
///     Ok(Redirect::to("/"))
/// }
/// ```
///
/// Calling it again in the same request adds to the messages already flashed.
#[must_use]
pub fn flash(session: &Session) -> SessionNotifier {
    Notifier::new(SessionStore::new(session.clone()))
}

/// The messages to show now: the ones the previous request flashed, or the ones this request flashed. Use it to render
/// them yourself. Reading does not remove them; the framework drops them after the next request.
#[must_use]
pub fn pending(session: &Session) -> Vec<Message> {
    SessionStore::new(session.clone()).pending()
}
