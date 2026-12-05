# laravel-flash

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

Flash notifications for [Laravel Rust](https://laravel.com/rust): `success`, `error`, `warning` and `info` messages,
overlay modals, alerts that must be dismissed, several messages in one request, shown on the next page as Bootstrap
markup. It is the counterpart of the PHP package [laracasts/flash](https://github.com/laracasts/flash) by Jeffrey Way,
with the same session key (`flash_notification`) and the same message fields.

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x and 0.2.x) is in beta and its API may change before 1.0. All framework
> code in this crate lives in the `integration` module behind the `laravel` feature, so a framework change only
> touches that layer. The message types, the notifier and the HTML renderer do not depend on the framework.

## Installation

```shell
cargo add laravel-flash
```

Use only the messages, the notifier and the renderer, without Laravel Rust:

```shell
cargo add laravel-flash --no-default-features
```

## Usage in a Laravel Rust application

Register the provider, flash in a handler, show the messages in a view.

```rust
use laravel::foundation::Application;
use laravel_flash::FlashServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(FlashServiceProvider);
})
```

```rust
use laravel::http::{Redirect, Request};
use laravel_flash::FlashRequest;

async fn store(request: Request) -> laravel::Result<Redirect> {
    request.flash()?.success("Welcome Aboard!");

    Ok(Redirect::to("/"))
}
```

```html
<!-- any MiniJinja view of a route in the `web` group -->
<div class="container">
    {{ flash_message() }}

    <p>Welcome to my website...</p>
</div>
```

Flash data is session flash data: the messages are available for the rest of the request and for the whole next one,
and the framework removes them after that. Handlers need the `web` group, which starts the session.

Without a `Request` (for example in a handler that takes `Session`), call the function instead:

```rust
use laravel::session::Session;
use laravel_flash::flash;

async fn store(session: Session) -> Redirect {
    flash(&session).success("Welcome Aboard!");

    Redirect::to("/")
}
```

### Levels, overlays and chaining

The adding methods start a new message; the modifiers change the message added last.

| PHP | Rust |
| --- | --- |
| `flash('Message')` | `flash.message("Message")` |
| `flash()->info('Message')` | `flash.info("Message")` |
| `flash()->success('Message')` | `flash.success("Message")` |
| `flash()->warning('Message')` | `flash.warning("Message")` |
| `flash()->error('Message')` | `flash.error("Message")` (the level is `danger`) |
| `flash('Message')->success()` | `flash.message("Message").level(Level::Success)` |
| `flash()->overlay('Modal Message', 'Modal Title')` | `flash.overlay("Modal Message", "Modal Title")` |
| `flash('Message')->overlay()` | `flash.message("Message").as_overlay("Notice")` |
| `flash('Message')->important()` | `flash.message("Message").important()` |
| `flash('Message')->error()->important()` | `flash.error("Message").important()` |
| `flash()->clear()` | `flash.clear()` |
| `flash('Message 1'); flash('Message 2')->important();` | `flash.message("Message 1"); flash.message("Message 2").important();` |

```rust
let mut flash = request.flash()?;

flash.message("Message 1");
flash.error("Sorry! Please try again.").important();
flash.overlay("You are now a member!", "Yay");
```

The next page shows three messages: an info alert, a dismissible danger alert and a modal.

`clear()` removes every notification, both the ones flashed in this request and the ones the previous request left
for this page. In PHP it only emptied the notifier's own list.

### The message

`Message` has the fields of the PHP object, as public fields and in the stored JSON: `message`, `level`, `title`,
`important` and `overlay`. `Level` is `Info`, `Success`, `Warning`, `Danger` or `Custom("name")` for a theme with its
own `alert-name` class. An overlay without a title is titled `Notice`.

## Showing the messages

### The bundled markup

`flash_message()` is the counterpart of `@include('flash::message')`. It prints the pending messages as alerts and
modals and then forgets them, as the PHP view does, so a second call in the same page prints nothing.

```html
{{ flash_message() }}
{{ flash_message(style="bootstrap5") }}
```

The markup of the PHP views is Bootstrap 3 (`close`, `data-dismiss`). That is the default, so output is the same as in
PHP. For Bootstrap 4 and 5 (`btn-close`, `data-bs-dismiss`) set `FLASH_STYLE=bootstrap5` or pass `style=`. Like in
PHP, the pages need the Bootstrap JavaScript for the close buttons and the modal, and `$('#flash-overlay-modal').modal()`
(or the Bootstrap 5 equivalent) to open an overlay:

```html
<script>
    $('#flash-overlay-modal').modal();
</script>
```

To hide ordinary alerts after a few seconds, as in the PHP readme (important ones keep `alert-important`):

```html
<script>
    $('div.alert').not('.alert-important').delay(3000).fadeOut(350);
</script>
```

**Escaping.** The PHP view prints the message unescaped (`{!! !!}`). This crate escapes the message, the title and the
level, so a message built from user input cannot inject markup. A message you write yourself and that carries markup,
such as a link, opts in with `as_html()`:

```rust
flash.message(r#"Read the <a href="/terms">terms</a>."#).as_html();
```

The title is always escaped.

### Custom rendering

`flash_messages()` returns the pending messages as a list and does not consume them:

```html
{% for note in flash_messages() %}
    <div class="toast toast-{{ note.level }}">{{ note.title }} {{ note.message }}</div>
{% endfor %}
```

In Rust, `laravel_flash::pending(&session)` returns the same list as `Vec<Message>`, and `render(&messages, &options)`
turns any list into the bundled HTML. Without MiniJinja (`default-features = false, features = ["laravel"]`) you render
it yourself and the functions above are not registered.

## Configuration

Settings come from the environment, as in the other OzSuite packages:

| Variable | Default | Meaning |
| --- | --- | --- |
| `FLASH_STYLE` | `bootstrap3` | `bootstrap3` (the PHP markup) or `bootstrap5`. An unknown value fails the view with a 500. |
| `FLASH_MODAL_CLASS` | `flash-modal` | Extra class of the overlay modal. |

Override single fields in code with `config.section_mut::<FlashConfig>().style = "bootstrap5".into()`.

## Without Laravel Rust

```rust
use laravel_flash::{HtmlOptions, Level, MemoryStore, Notifier, Store, render};

let store = MemoryStore::new();
let mut flash = Notifier::new(store.clone());

flash.success("Saved");
flash.message("Careful").level(Level::Warning).important();

store.next_request(); // the next request sees both
let html = render(&store.pending(), &HtmlOptions::default());
```

`Store` is the counterpart of `SessionStore`: implement it to keep messages in a cookie, a cache or a database.
[`examples/plain.rs`](examples/plain.rs) is a complete program.

## Coverage of laracasts/flash

| PHP package | Here |
| --- | --- |
| `flash()`, `info`, `success`, `warning`, `error`, `message` | Done |
| `overlay` with a title, `important`, chaining messages, `clear` | Done (`clear` also drops pending messages) |
| Session key `flash_notification`, message fields | Done |
| `flash::message` and `flash::modal` views | Done as `flash_message()`, Bootstrap 3 and 5 |
| Messages printed unescaped | Changed: escaped, `as_html()` opts in |
| `Flash` facade, `Macroable` macros | Not applicable: use the notifier or `FlashRequest` |
| `vendor:publish` of the views | Not applicable: the markup is code, `flash_messages()` renders your own |
| `ArrayAccess` on the message | Not applicable: public fields |
| Binding of `SessionStore` in the container | Not applicable: `SessionStore`, `MemoryStore` or your own `Store` |

## Feature flags

| Feature | Default | Enables |
| --- | --- | --- |
| `laravel` | yes | `FlashServiceProvider`, `FlashConfig`, `SessionStore`, `flash`, `pending` and `FlashRequest`. |
| `minijinja` | yes | The `flash_message()` and `flash_messages()` view functions and their `web` middleware (needs `laravel`). |

With `--no-default-features` you get `Message`, `Level`, `Notifier`, `Store`, `MemoryStore`, `Style`, `HtmlOptions`,
`render` and `escape` only.

## Testing

```shell
cargo test
cargo test --no-default-features
```

The core is covered by unit tests (levels, chaining, overlays, clearing, the HTML and its escaping). The integration
tests run an in-process application: a message flashed by one request appears on the next page and is gone after
that. No external service is used.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-flash-rust): I reply within one working day.

## License

MIT. See [LICENSE](LICENSE). The API mirrors `laracasts/flash` (MIT, per its `composer.json`); see [NOTICE](NOTICE).
