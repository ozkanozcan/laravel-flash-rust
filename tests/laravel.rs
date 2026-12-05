//! The Laravel Rust integration: a message flashed in one request shows up in the next one and then disappears.
#![cfg(feature = "laravel")]

use laravel::foundation::ApplicationBuilder;
use laravel::http::{Redirect, Request};
use laravel::session::Session;
use laravel::testing::prelude::*;
use laravel_flash::{FlashConfig, FlashRequest, FlashServiceProvider, Level, Message, flash, pending};

async fn store(request: Request) -> laravel::Result<Redirect> {
    request.flash()?.success("Welcome Aboard!");

    Ok(Redirect::to("/inbox"))
}

async fn several(request: Request) -> laravel::Result<Redirect> {
    let mut notifier = request.flash()?;

    notifier.message("Message 1");
    notifier.error("Sorry! Please try again.").important();
    notifier.overlay("You are now a member!", "Yay");

    Ok(Redirect::to("/inbox"))
}

/// Two separate calls in one request add up instead of overwriting each other.
async fn twice(session: Session) -> Redirect {
    flash(&session).info("first");
    flash(&session).warning("second");

    Redirect::to("/inbox")
}

async fn cleared(request: Request) -> laravel::Result<Redirect> {
    let mut notifier = request.flash()?;

    notifier.message("never shown");
    notifier.clear();
    notifier.success("only this");

    Ok(Redirect::to("/inbox"))
}

async fn inbox(session: Session) -> String {
    serde_json::to_string(&pending(&session)).unwrap()
}

async fn same_request(request: Request) -> laravel::Result<String> {
    request.flash()?.info("right now");

    Ok(serde_json::to_string(&pending(request.session()?)).unwrap())
}

async fn api_flash(request: Request) -> laravel::Result<&'static str> {
    request.flash()?.info("no session here");

    Ok("unreachable")
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(FlashServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/store", store);
                route.post("/several", several);
                route.post("/twice", twice);
                route.post("/cleared", cleared);
                route.get("/inbox", inbox);
                route.get("/same-request", same_request);
            });
            routing.api(|route| {
                route.get("/flash", api_flash);
            });
        })
}

fn create() -> Application {
    configure().create()
}

fn read(body: &str) -> Vec<Message> {
    serde_json::from_str(body).unwrap()
}

#[laravel::test(app = create)]
async fn a_message_flashed_in_one_request_shows_in_the_next_and_then_disappears(app: Application) {
    let saved = app.post("/store").await;
    saved
        .assert_redirect_to("/inbox")
        .assert_session_present("flash_notification");

    let next = app.get("/inbox").with_cookies_from(&saved).await;
    let messages = read(&next.text());

    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].message, "Welcome Aboard!");
    assert_eq!(messages[0].level, Level::Success);

    let after = app.get("/inbox").with_cookies_from(&saved).await;

    assert_eq!(after.text(), "[]", "the flash data is gone after one request");
    after.assert_session_missing("flash_notification");
}

#[laravel::test(app = create)]
async fn several_messages_are_chained_in_one_request(app: Application) {
    let saved = app.post("/several").await;
    let messages = read(&app.get("/inbox").with_cookies_from(&saved).await.text());

    assert_eq!(messages.len(), 3);
    assert_eq!(messages[0], Message::new("Message 1"));
    assert_eq!(messages[1].level, Level::Danger);
    assert!(messages[1].important);
    assert!(messages[2].overlay);
    assert_eq!(messages[2].title.as_deref(), Some("Yay"));
}

#[laravel::test(app = create)]
async fn separate_notifiers_in_one_request_add_up(app: Application) {
    let saved = app.post("/twice").await;
    let messages = read(&app.get("/inbox").with_cookies_from(&saved).await.text());

    assert_eq!(
        messages
            .iter()
            .map(|message| message.message.as_str())
            .collect::<Vec<_>>(),
        ["first", "second"]
    );
}

#[laravel::test(app = create)]
async fn clear_drops_the_messages_flashed_so_far(app: Application) {
    let saved = app.post("/cleared").await;
    let messages = read(&app.get("/inbox").with_cookies_from(&saved).await.text());

    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].message, "only this");
}

#[laravel::test(app = create)]
async fn a_message_is_readable_in_the_request_that_flashed_it(app: Application) {
    let messages = read(&app.get("/same-request").await.text());

    assert_eq!(messages, [Message::new("right now")]);
}

#[laravel::test(app = create)]
async fn without_flashed_messages_the_list_is_empty(app: Application) {
    assert_eq!(app.get("/inbox").await.text(), "[]");
}

#[laravel::test(app = create)]
async fn a_route_without_a_session_is_a_server_error(app: Application) {
    app.get("/api/flash").await.assert_status(500);
}

#[test]
fn the_config_section_converts_to_html_options_and_validates_the_style() {
    let defaults = FlashConfig {
        style: "bootstrap3".to_owned(),
        modal_class: "flash-modal".to_owned(),
    };
    assert_eq!(defaults.html_options().unwrap(), laravel_flash::HtmlOptions::default());

    let broken = FlashConfig {
        style: "tailwind".to_owned(),
        modal_class: String::new(),
    };
    assert!(broken.html_options().is_err());
}
