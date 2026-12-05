//! The framework-independent core: levels, chaining, overlays, clearing and the HTML.

use laravel_flash::{
    DEFAULT_OVERLAY_TITLE, Error, HtmlOptions, Level, MemoryStore, Message, Notifier, Store, Style, render,
};

fn notifier() -> (MemoryStore, Notifier<MemoryStore>) {
    let store = MemoryStore::new();

    (store.clone(), Notifier::new(store))
}

fn levels(messages: &[Message]) -> Vec<String> {
    messages.iter().map(|message| message.level.to_string()).collect()
}

#[test]
fn a_plain_message_is_info() {
    let (store, mut flash) = notifier();

    flash.message("Welcome Aboard!");

    let pending = store.pending();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].message, "Welcome Aboard!");
    assert_eq!(pending[0].level, Level::Info);
    assert_eq!(pending[0].title, None);
    assert!(!pending[0].important);
    assert!(!pending[0].overlay);
}

#[test]
fn every_level_sets_its_name_and_error_is_danger() {
    let (store, mut flash) = notifier();

    flash.info("a").success("b").warning("c").error("d");

    assert_eq!(levels(&store.pending()), ["info", "success", "warning", "danger"]);
}

#[test]
fn modifiers_change_the_last_message() {
    let (store, mut flash) = notifier();

    flash.message("first");
    flash.message("second").level(Level::Success).important();

    let pending = store.pending();
    assert_eq!(pending[0].level, Level::Info);
    assert!(!pending[0].important);
    assert_eq!(pending[1].level, Level::Success);
    assert!(pending[1].important);
}

#[test]
fn a_custom_level_is_kept_as_given() {
    let (store, mut flash) = notifier();

    flash.message("Hi").level("primary");

    assert_eq!(store.pending()[0].level, Level::Custom("primary".to_owned()));
    assert_eq!(Level::from("danger"), Level::Danger);
    assert_eq!(Level::from("primary").as_str(), "primary");
}

#[test]
fn several_messages_can_be_chained_in_one_request() {
    let (store, mut flash) = notifier();

    flash.message("Message 1");
    flash.message("Message 2").important();
    flash.success("Message 3").title("Heads up");

    let pending = store.pending();
    assert_eq!(pending.len(), 3);
    assert_eq!(pending[1].message, "Message 2");
    assert!(pending[1].important);
    assert_eq!(pending[2].title.as_deref(), Some("Heads up"));
    assert_eq!(flash.messages().len(), 3);
}

#[test]
fn an_overlay_has_a_title_and_defaults_to_notice() {
    let (store, mut flash) = notifier();

    flash.overlay("You are now a member!", "Yay");
    flash.overlay("No title given", "");

    let pending = store.pending();
    assert!(pending[0].overlay);
    assert_eq!(pending[0].title.as_deref(), Some("Yay"));
    assert_eq!(pending[1].title.as_deref(), Some(DEFAULT_OVERLAY_TITLE));
    assert_eq!(DEFAULT_OVERLAY_TITLE, "Notice");
}

#[test]
fn an_existing_message_can_become_an_overlay() {
    let (store, mut flash) = notifier();

    flash.message("Modal Message").as_overlay("Modal Title");

    let pending = store.pending();
    assert!(pending[0].overlay);
    assert_eq!(pending[0].title.as_deref(), Some("Modal Title"));
    assert_eq!(pending[0].message, "Modal Message");
}

#[test]
fn modifiers_without_a_message_do_nothing() {
    let (store, mut flash) = notifier();

    flash
        .important()
        .level(Level::Danger)
        .title("x")
        .as_overlay("y")
        .as_html();

    assert!(flash.messages().is_empty());
    assert!(store.pending().is_empty());
}

#[test]
fn an_empty_message_is_ignored() {
    let (store, mut flash) = notifier();

    flash.message("");
    flash.success("");

    assert!(store.pending().is_empty());
}

#[test]
fn clear_removes_everything() {
    let (store, mut flash) = notifier();

    flash.message("one").message("two");
    flash.clear();

    assert!(flash.messages().is_empty());
    assert!(store.pending().is_empty());
    assert!(store.queued().is_empty());

    flash.message("three");
    assert_eq!(store.pending().len(), 1);
}

#[test]
fn clear_also_drops_what_the_previous_request_left() {
    let (store, mut flash) = notifier();

    flash.message("old");
    store.next_request();
    assert_eq!(store.pending().len(), 1);

    Notifier::new(store.clone()).clear();

    assert!(store.pending().is_empty());
}

#[test]
fn a_second_notifier_adds_to_the_same_request() {
    let (store, mut first) = notifier();

    first.message("one");
    Notifier::new(store.clone()).message("two");

    let pending = store.pending();
    assert_eq!(
        pending.iter().map(|m| m.message.as_str()).collect::<Vec<_>>(),
        ["one", "two"]
    );
}

#[test]
fn messages_last_one_more_request_and_then_disappear() {
    let (store, mut flash) = notifier();

    flash.success("Saved");
    assert_eq!(store.pending().len(), 1, "visible in the same request");

    store.next_request();
    assert_eq!(store.pending().len(), 1, "visible in the next request");
    assert!(store.queued().is_empty(), "but not queued again");

    store.next_request();
    assert!(store.pending().is_empty(), "gone after that");
}

#[test]
fn flashing_again_in_the_next_request_replaces_the_old_messages() {
    let (store, mut flash) = notifier();

    flash.message("old");
    store.next_request();
    Notifier::new(store.clone()).message("new");

    let pending = store.pending();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].message, "new");
}

#[test]
fn the_stored_form_has_the_php_field_names() {
    let message = Message::overlay("Body", "Title").with_level(Level::Warning).important();
    let json = serde_json::to_value(&message).unwrap();

    assert_eq!(
        json,
        serde_json::json!({
            "message": "Body",
            "level": "warning",
            "title": "Title",
            "important": true,
            "overlay": true,
        })
    );
    assert_eq!(serde_json::from_value::<Message>(json).unwrap(), message);
}

#[test]
fn a_minimal_stored_message_reads_with_defaults() {
    let message: Message = serde_json::from_str(r#"{"message":"Hi"}"#).unwrap();

    assert_eq!(message, Message::new("Hi"));
}

#[test]
fn an_alert_renders_with_its_level() {
    let html = Message::new("Saved")
        .with_level(Level::Success)
        .html(&HtmlOptions::default());

    assert_eq!(html, r#"<div class="alert alert-success" role="alert">Saved</div>"#);
}

#[test]
fn an_important_alert_has_a_close_button() {
    let html = Message::new("Careful")
        .with_level(Level::Danger)
        .important()
        .html(&HtmlOptions::default());

    assert_eq!(
        html,
        r#"<div class="alert alert-danger alert-important" role="alert"><button type="button" class="close" data-dismiss="alert" aria-hidden="true">&times;</button>Careful</div>"#
    );
}

#[test]
fn bootstrap_five_uses_its_own_close_button() {
    let options = HtmlOptions::new(Style::Bootstrap5);
    let html = Message::new("Careful").important().html(&options);

    assert!(html.contains("alert-dismissible fade show"), "{html}");
    assert!(html.contains(r#"class="btn-close" data-bs-dismiss="alert""#), "{html}");
    assert!(!html.contains("data-dismiss"), "{html}");
}

#[test]
fn an_overlay_renders_the_modal() {
    let html = Message::overlay("You are now a member!", "Yay").html(&HtmlOptions::default());

    assert!(
        html.starts_with(r#"<div id="flash-overlay-modal" class="modal fade flash-modal">"#),
        "{html}"
    );
    assert!(html.contains(r#"<h4 class="modal-title">Yay</h4>"#), "{html}");
    assert!(html.contains("<p>You are now a member!</p>"), "{html}");
    assert!(html.contains(r#"data-dismiss="modal">Close</button>"#), "{html}");
}

#[test]
fn a_bootstrap_five_overlay_uses_its_attributes() {
    let html = Message::overlay("Body", "Title").html(&HtmlOptions::new(Style::Bootstrap5));

    assert!(html.contains(r#"<h5 class="modal-title">Title</h5>"#), "{html}");
    assert!(html.contains(r#"data-bs-dismiss="modal""#), "{html}");
    assert!(!html.contains("data-dismiss"), "{html}");
}

#[test]
fn the_modal_class_is_configurable() {
    let mut options = HtmlOptions {
        modal_class: "my-modal".to_owned(),
        ..HtmlOptions::default()
    };

    assert!(
        Message::overlay("b", "t")
            .html(&options)
            .contains(r#"class="modal fade my-modal""#)
    );

    options.modal_class.clear();
    assert!(
        Message::overlay("b", "t")
            .html(&options)
            .contains(r#"class="modal fade">"#)
    );
}

#[test]
fn the_message_the_title_and_the_level_are_escaped() {
    let options = HtmlOptions::default();
    let alert = Message::new(r#"<script>alert("x")</script> & 'y'"#)
        .with_level(Level::Custom(r#""><b>"#.to_owned()))
        .html(&options);

    assert!(!alert.contains("<script>"), "{alert}");
    assert!(!alert.contains("<b>"), "{alert}");
    assert!(
        alert.contains("&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt; &amp; &#39;y&#39;"),
        "{alert}"
    );

    let modal = Message::overlay("<i>body</i>", "<u>title</u>").html(&options);

    assert!(!modal.contains("<i>") && !modal.contains("<u>"), "{modal}");
    assert!(
        modal.contains("&lt;u&gt;title&lt;/u&gt;") && modal.contains("&lt;i&gt;body&lt;/i&gt;"),
        "{modal}"
    );
}

#[test]
fn trusted_html_is_printed_as_it_is_but_the_title_stays_escaped() {
    let options = HtmlOptions::default();
    let alert = Message::new(r#"See <a href="/x">this</a>"#).as_html().html(&options);

    assert!(alert.contains(r#"See <a href="/x">this</a>"#), "{alert}");

    let modal = Message::overlay("<b>bold</b>", "<b>t</b>").as_html().html(&options);

    assert!(modal.contains("<p><b>bold</b></p>"), "{modal}");
    assert!(modal.contains("&lt;b&gt;t&lt;/b&gt;"), "{modal}");
}

#[test]
fn render_joins_messages_and_gives_nothing_for_none() {
    let options = HtmlOptions::default();
    let messages = [Message::new("a"), Message::new("b").with_level(Level::Warning)];
    let html = render(&messages, &options);

    assert_eq!(html.matches("<div class=\"alert").count(), 2);
    assert!(html.find("alert-info").unwrap() < html.find("alert-warning").unwrap());
    assert_eq!(render(&[], &options), "");
}

#[test]
fn styles_parse_from_their_names() {
    assert_eq!("bootstrap5".parse::<Style>(), Ok(Style::Bootstrap5));
    assert_eq!(" Bootstrap3 ".parse::<Style>(), Ok(Style::Bootstrap3));
    assert_eq!(
        "tailwind".parse::<Style>(),
        Err(Error::UnknownStyle("tailwind".to_owned()))
    );
    assert_eq!(Style::default().as_str(), "bootstrap3");
}
