use ::laravel::config::{Config, Env};
use ::laravel::foundation::ServiceProvider;

#[cfg(feature = "minijinja")]
use ::laravel::container::Registrar;

/// Registers the `flash` config section. With the `minijinja` feature it also adds the `flash_message()` and
/// `flash_messages()` view functions and the `web` middleware that lets them reach the session.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(FlashServiceProvider);
/// })
/// ```
///
/// The provider is optional for handlers: [`flash`](crate::flash) and [`FlashRequest`](crate::FlashRequest) only
/// need the session.
#[derive(Debug, Clone, Copy, Default)]
pub struct FlashServiceProvider;

impl ServiceProvider for FlashServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    #[cfg(feature = "minijinja")]
    fn register(&self, app: &mut Registrar) {
        app.middleware().web(|web| {
            web.append(crate::integration::view::RememberSession);
        });
        app.views().minijinja(crate::integration::view::install);
    }
}
