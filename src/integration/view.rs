//! The `flash_message()` and `flash_messages()` view functions, behind the `minijinja` feature.
//!
//! A view function cannot see the request, so a `web` middleware keeps the request's session in a task-local for the
//! rest of the request. The functions read it back.

use ::laravel::http::{Middleware, Next, Request, Response};
use ::laravel::session::Session;
use ::laravel::view::minijinja::value::Kwargs;
use ::laravel::view::minijinja::{Environment, Error as ViewError, ErrorKind, Value};

use crate::error::Error;
use crate::integration::config::FlashConfig;
use crate::integration::session::SessionStore;
use crate::render::{HtmlOptions, Style, render};
use crate::store::Store;

tokio::task_local! {
    /// The request's session, for the view functions.
    static SESSION: Session;
}

/// `web` middleware that gives the view functions the request's session. The service provider adds it.
#[derive(Debug, Clone, Copy, Default)]
pub struct RememberSession;

impl Middleware for RememberSession {
    async fn handle(&self, request: Request, next: Next) -> ::laravel::Result<Response> {
        let Ok(session) = request.session().cloned() else {
            return Ok(next.run(request).await);
        };

        Ok(SESSION.scope(session, next.run(request)).await)
    }
}

fn store() -> Option<SessionStore> {
    SESSION.try_with(|session| SessionStore::new(session.clone())).ok()
}

/// Adds `flash_message(style=none)`, the `@include('flash::message')` of the PHP package, and `flash_messages()`.
///
/// ```text
/// {{ flash_message() }}
/// {{ flash_message(style="bootstrap5") }}
/// {% for note in flash_messages() %}<p class="{{ note.level }}">{{ note.message }}</p>{% endfor %}
/// ```
///
/// `flash_message()` prints the pending notifications as alerts and modals and then forgets them, as the PHP view
/// does. `flash_messages()` returns them as a list of objects (`message`, `level`, `title`, `important`, `overlay`)
/// and leaves them in the session. Both give nothing on a page outside the `web` group.
pub(crate) fn install(environment: &mut Environment<'static>) {
    environment.add_function("flash_message", |kwargs: Kwargs| {
        let options = options(&kwargs)?;
        let Some(store) = store() else {
            return Ok::<_, ViewError>(Value::from_safe_string(String::new()));
        };

        let html = render(&store.pending(), &options);
        store.forget();

        Ok(Value::from_safe_string(html))
    });

    environment.add_function("flash_messages", || {
        let messages = store().map(|store| store.pending()).unwrap_or_default();

        Value::from_serialize(&messages)
    });
}

fn options(kwargs: &Kwargs) -> Result<HtmlOptions, ViewError> {
    let mut options = ::laravel::config()
        .section::<FlashConfig>()
        .html_options()
        .map_err(failed)?;

    if let Some(style) = kwargs.get::<Option<String>>("style")? {
        options.style = style.parse::<Style>().map_err(failed)?;
    }

    kwargs.assert_all_used()?;

    Ok(options)
}

fn failed(error: Error) -> ViewError {
    ViewError::new(ErrorKind::InvalidOperation, error.to_string())
}
