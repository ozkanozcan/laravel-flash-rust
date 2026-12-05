//! The notifier, `Laracasts\Flash\FlashNotifier`.

use crate::level::Level;
use crate::message::Message;
use crate::store::Store;

/// Collects the flash messages of a request and hands them to a [`Store`], `FlashNotifier`.
///
/// Every call writes the whole list through to the store, as the PHP notifier does, so there is nothing to commit.
/// A notifier starts with the messages already flashed during this request, so two notifiers over the same store
/// add to one list instead of overwriting each other.
///
/// The adding methods start a new message. The modifiers ([`level`](Self::level), [`title`](Self::title),
/// [`important`](Self::important), [`as_overlay`](Self::as_overlay), [`as_html`](Self::as_html)) change the most
/// recently added one, like `flash('Message')->important()`. Without a message they do nothing.
///
/// ```
/// use laravel_flash::{Level, MemoryStore, Notifier, Store};
///
/// let store = MemoryStore::new();
/// let mut flash = Notifier::new(store.clone());
///
/// flash.message("Message 1");
/// flash.message("Sorry! Please try again.").level(Level::Danger).important();
/// flash.overlay("You are now a member!", "Yay");
///
/// assert_eq!(store.pending().len(), 3);
/// ```
#[derive(Debug, Clone)]
pub struct Notifier<S: Store> {
    store: S,
    messages: Vec<Message>,
}

impl<S: Store> Notifier<S> {
    /// A notifier over `store`.
    #[must_use]
    pub fn new(store: S) -> Self {
        let messages = store.queued();

        Self { store, messages }
    }

    /// Flash an `info` message, `flash('Message')`. An empty message is ignored.
    pub fn message(&mut self, message: impl Into<String>) -> &mut Self {
        self.add(Message::new(message))
    }

    /// Flash an `info` message, `flash()->info()`.
    pub fn info(&mut self, message: impl Into<String>) -> &mut Self {
        self.add(Message::new(message).with_level(Level::Info))
    }

    /// Flash a `success` message, `flash()->success()`.
    pub fn success(&mut self, message: impl Into<String>) -> &mut Self {
        self.add(Message::new(message).with_level(Level::Success))
    }

    /// Flash a `danger` message, `flash()->error()`.
    pub fn error(&mut self, message: impl Into<String>) -> &mut Self {
        self.add(Message::new(message).with_level(Level::Danger))
    }

    /// Flash a `warning` message, `flash()->warning()`.
    pub fn warning(&mut self, message: impl Into<String>) -> &mut Self {
        self.add(Message::new(message).with_level(Level::Warning))
    }

    /// Flash an overlay modal with a title, `flash()->overlay('Modal Message', 'Modal Title')`.
    pub fn overlay(&mut self, message: impl Into<String>, title: impl Into<String>) -> &mut Self {
        self.add(Message::overlay(message, title))
    }

    /// Flash a message you built yourself. An empty message is ignored.
    pub fn add(&mut self, message: Message) -> &mut Self {
        if !message.message.is_empty() {
            self.messages.push(message);
            self.flash();
        }

        self
    }

    /// Set the level of the last message.
    pub fn level(&mut self, level: impl Into<Level>) -> &mut Self {
        self.update_last(|message| message.level = level.into())
    }

    /// Set the title of the last message.
    pub fn title(&mut self, title: impl Into<String>) -> &mut Self {
        self.update_last(|message| message.title = Some(title.into()))
    }

    /// Add a close button to the last message, `flash('Message')->important()`.
    pub fn important(&mut self) -> &mut Self {
        self.update_last(|message| message.important = true)
    }

    /// Turn the last message into an overlay with a title, `flash('Message')->overlay()`.
    pub fn as_overlay(&mut self, title: impl Into<String>) -> &mut Self {
        let title = title.into();

        self.update_last(|message| *message = message.clone().as_overlay(title))
    }

    /// Mark the last message as trusted HTML. Never use it for user input.
    pub fn as_html(&mut self) -> &mut Self {
        self.update_last(|message| message.html = true)
    }

    /// Remove every notification: the ones flashed in this request and the ones the previous request left, `clear()`.
    pub fn clear(&mut self) -> &mut Self {
        self.messages.clear();
        self.store.forget();
        self
    }

    /// The messages flashed during this request.
    #[must_use]
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// The messages a view shows now, see [`Store::pending`].
    #[must_use]
    pub fn pending(&self) -> Vec<Message> {
        self.store.pending()
    }

    /// The store the notifier writes to.
    #[must_use]
    pub fn store(&self) -> &S {
        &self.store
    }

    fn update_last(&mut self, update: impl FnOnce(&mut Message)) -> &mut Self {
        if let Some(last) = self.messages.last_mut() {
            update(last);
            self.flash();
        }

        self
    }

    fn flash(&self) {
        self.store.flash(&self.messages);
    }
}
