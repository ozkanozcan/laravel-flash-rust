# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.1.4] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.1.3] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.1.2] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.1.1] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.1.0] - 2026-12-05

First release. A Rust counterpart of the PHP package `laracasts/flash`.

### Added

- `Message` with the fields of the PHP object (`message`, `level`, `title`, `important`, `overlay`) and `Level`
  (`Info`, `Success`, `Warning`, `Danger`, `Custom`).
- `Notifier`: `message`, `info`, `success`, `warning`, `error`, `overlay`, the modifiers `level`, `title`, `important`,
  `as_overlay` and `as_html`, and `clear`. Several messages chain in one request.
- `Store` (the `SessionStore` interface) and `MemoryStore`, which ages flash data like a session.
- HTML for the bundled views: `render`, `Message::html`, `HtmlOptions` and `Style` (Bootstrap 3 as in the PHP views,
  Bootstrap 5). Messages, titles and levels are escaped; `as_html()` marks trusted markup.
- The `laravel` feature: `FlashServiceProvider`, the `flash` config section (`FLASH_STYLE`, `FLASH_MODAL_CLASS`),
  `SessionStore` over the request's session under the `flash_notification` key, `flash`, `pending` and
  `FlashRequest::flash`.
- The `minijinja` feature: the `flash_message()` and `flash_messages()` view functions and the `web` middleware that
  gives them the session.
- NOTICE about `laracasts/flash`.
