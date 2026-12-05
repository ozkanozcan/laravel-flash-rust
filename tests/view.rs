//! The `flash_message()` and `flash_messages()` template functions.
#![cfg(feature = "minijinja")]

use laravel::foundation::ApplicationBuilder;
use laravel::http::{Redirect, Request};
use laravel::testing::prelude::*;
use laravel::view::{View, view};
use laravel_flash::{FlashRequest, FlashServiceProvider};

async fn save(request: Request) -> laravel::Result<Redirect> {
    request.flash()?.success("Saved <b>it</b>");
    request.flash()?.error("Sorry! Please try again.").important();
    request.flash()?.overlay("You are now a member!", "Yay");

    Ok(Redirect::to("/page"))
}

async fn rendered_right_away(request: Request) -> laravel::Result<View> {
    request.flash()?.info("right now");

    Ok(view("flash::page", ()))
}

async fn page() -> View {
    view("flash::page", ())
}

async fn bootstrap5() -> View {
    view("flash::bootstrap5", ())
}

async fn twice() -> View {
    view("flash::twice", ())
}

async fn custom() -> View {
    view("flash::custom", ())
}

async fn broken() -> View {
    view("flash::broken", ())
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(FlashServiceProvider);
        })
        .with_views(|views, _| {
            views.namespace("flash", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/views"));
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/save", save);
                route.get("/page", page);
                route.get("/right-away", rendered_right_away);
                route.get("/bootstrap5", bootstrap5);
                route.get("/twice", twice);
                route.get("/custom", custom);
                route.get("/broken", broken);
            });
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn a_flashed_message_is_rendered_on_the_next_page_and_then_gone(app: Application) {
    let saved = app.post("/save").await;
    let shown = app.get("/page").with_cookies_from(&saved).await.text();

    assert!(
        shown.contains(r#"<div class="alert alert-success" role="alert">Saved &lt;b&gt;it&lt;/b&gt;</div>"#),
        "{shown}"
    );
    assert!(
        shown.contains(r#"class="alert alert-danger alert-important""#),
        "{shown}"
    );
    assert!(shown.contains(r#"data-dismiss="alert""#), "{shown}");
    assert!(
        shown.contains(r#"<div id="flash-overlay-modal" class="modal fade flash-modal">"#),
        "{shown}"
    );
    assert!(shown.contains(r#"<h4 class="modal-title">Yay</h4>"#), "{shown}");
    assert!(!shown.contains("&amp;lt;"), "the markup is not escaped twice: {shown}");

    let gone = app.get("/page").with_cookies_from(&saved).await.text();

    assert!(!gone.contains("alert"), "{gone}");
    assert!(!gone.contains("modal"), "{gone}");
}

#[laravel::test(app = create)]
async fn a_page_without_messages_renders_nothing(app: Application) {
    assert_eq!(app.get("/page").await.text().trim(), "<main></main>");
}

#[laravel::test(app = create)]
async fn rendering_consumes_the_messages_like_the_php_view(app: Application) {
    let first = app.get("/right-away").await;
    let html = first.text();

    assert!(html.contains("right now"), "{html}");

    let next = app.get("/page").with_cookies_from(&first).await.text();

    assert!(
        !next.contains("right now"),
        "a message that was shown is not shown again: {next}"
    );
}

#[laravel::test(app = create)]
async fn a_second_call_in_the_same_page_has_nothing_left_to_show(app: Application) {
    let saved = app.post("/save").await;
    let html = app.get("/twice").with_cookies_from(&saved).await.text();
    let (first, second) = html.split_once('|').unwrap();

    assert!(first.contains("alert-success"), "{html}");
    assert!(!second.contains("alert"), "{html}");
}

#[laravel::test(app = create)]
async fn flash_messages_returns_the_pending_list_for_custom_rendering(app: Application) {
    let saved = app.post("/save").await;
    let first = app.get("/custom").with_cookies_from(&saved).await.text();

    assert!(
        first.contains(r#"<p class="success" data-important="false">Saved &lt;b&gt;it&lt;/b&gt;</p>"#),
        "{first}"
    );
    assert!(
        first.contains(r#"<p class="danger" data-important="true">Sorry! Please try again.</p>"#),
        "{first}"
    );

    // Reading the list does not consume it: the view reads it twice and the second read still sees the messages.
    assert!(!first.contains("none"), "{first}");

    let none = app.get("/custom").await.text();
    assert!(none.contains("none"), "{none}");
}

#[tokio::test]
async fn the_config_chooses_the_style() {
    let app = configure().with_envs([("FLASH_STYLE", "bootstrap5")]).create();
    let saved = app.post("/save").await;
    let html = app.get("/page").with_cookies_from(&saved).await.text();

    assert!(html.contains("alert-dismissible fade show"), "{html}");
    assert!(html.contains(r#"<h5 class="modal-title">Yay</h5>"#), "{html}");
    assert!(!html.contains("data-dismiss"), "{html}");
}

#[laravel::test(app = create)]
async fn the_style_argument_overrides_the_configuration(app: Application) {
    let saved = app.post("/save").await;
    let html = app.get("/bootstrap5").with_cookies_from(&saved).await.text();

    assert!(html.contains(r#"data-bs-dismiss="alert""#), "{html}");
}

#[laravel::test(app = create)]
async fn an_unknown_style_fails_the_render(app: Application) {
    app.get("/broken").await.assert_status(500);
}
