use ::laravel::http::Request;

use crate::integration::session::{SessionNotifier, flash};

/// Adds [`flash`](FlashRequest::flash) to [`Request`].
pub trait FlashRequest {
    /// The notifier of the request's session.
    ///
    /// # Errors
    ///
    /// Fails with a `500` on a route without a session. Only routes in the `web` group have one.
    fn flash(&self) -> ::laravel::Result<SessionNotifier>;
}

impl FlashRequest for Request {
    fn flash(&self) -> ::laravel::Result<SessionNotifier> {
        Ok(flash(self.session()?))
    }
}
