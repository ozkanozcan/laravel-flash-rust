use ::laravel::config::Section;

use crate::error::Result;
use crate::render::{HtmlOptions, Style};

/// The `flash` configuration section, read from the environment.
///
/// Override single fields in `src/app.rs` with `config.section_mut::<FlashConfig>().style = "bootstrap5".into()`.
#[derive(Debug, Clone, Section)]
pub struct FlashConfig {
    /// HTML flavor: `bootstrap3` (the markup of the PHP package) or `bootstrap5`.
    #[env("FLASH_STYLE", default = "bootstrap3")]
    pub style: String,
    /// The extra CSS class of the overlay modal, `flash-modal` in the PHP view.
    #[env("FLASH_MODAL_CLASS", default = "flash-modal")]
    pub modal_class: String,
}

impl FlashConfig {
    /// The HTML options for this configuration.
    ///
    /// # Errors
    ///
    /// [`crate::Error::UnknownStyle`] when `FLASH_STYLE` is not a known style.
    pub fn html_options(&self) -> Result<HtmlOptions> {
        Ok(HtmlOptions {
            style: self.style.parse::<Style>()?,
            modal_class: self.modal_class.clone(),
        })
    }
}
