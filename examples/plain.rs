//! Flash messages without the framework: the notifier over the in-memory store and the HTML renderer.

use laravel_flash::{HtmlOptions, Level, MemoryStore, Notifier, Store, Style, render};

fn main() {
    let store = MemoryStore::new();

    // Request 1: a handler flashes several messages and redirects.
    let mut flash = Notifier::new(store.clone());
    flash.message("Welcome Aboard!");
    flash
        .message("Sorry! Please try again.")
        .level(Level::Danger)
        .important();
    flash.overlay("You are now a member!", "Yay");
    store.next_request();

    // Request 2: the page shows them.
    println!("{}", render(&store.pending(), &HtmlOptions::default()));
    println!();
    println!("{}", render(&store.pending(), &HtmlOptions::new(Style::Bootstrap5)));
    store.next_request();

    // Request 3: nothing is left.
    assert!(store.pending().is_empty());
}
