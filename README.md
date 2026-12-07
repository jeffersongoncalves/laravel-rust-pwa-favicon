![Laravel Rust PWA Favicon](banners/laravel-rust-pwa-favicon.png)

# Laravel Rust PWA Favicon

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-pwa-favicon?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-pwa-favicon/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-pwa-favicon/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-pwa-favicon/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-pwa-favicon?style=flat-square)](LICENSE.md)

PWA favicon set for [Laravel for Rust](https://laravel.com/rust), on top of [laravel-rust-favicon](https://github.com/jeffersongoncalves/laravel-rust-favicon): a `/manifest.json` web app manifest whose icons come from the Vite build, plus the manifest link, `theme-color` and Apple web app `<head>` tags.

Rust port of [jeffersongoncalves/laravel-pwa-favicon](https://github.com/jeffersongoncalves/laravel-pwa-favicon). The Blade partial becomes `PwaFavicon::head()` (which includes the favicon tags); manifest fields come from `PWA_*` env vars and `PwaFaviconConfig`.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-pwa-favicon = { git = "https://github.com/jeffersongoncalves/laravel-rust-pwa-favicon" }
```

```rust
providers.add(laravel_rust_favicon::FaviconServiceProvider); // /favicon.ico, /browserconfig.xml
providers.add(laravel_rust_pwa_favicon::PwaFaviconServiceProvider); // /manifest.json
```

`Favicon` and `FaviconConfig` are re-exported. Without the favicon provider, its defaults are used for asset URLs.

| Env | Default | |
|---|---|---|
| `PWA_ENABLED` | `true` | Registers `/manifest.json` |
| `PWA_NAME` | `APP_NAME`, else `Laravel` | |
| `PWA_SHORT_NAME` | the name | Also the Apple web app title |
| `PWA_DESCRIPTION` | `A Progressive Web App built with Laravel.` | |
| `PWA_START_URL` | `/?source=pwa` | |
| `PWA_THEME_COLOR` | `#ffffff` | |
| `PWA_BACKGROUND_COLOR` | `#ffffff` | |
| `PWA_LANG` | `en` | |
| `PWA_STATUS_BAR_STYLE` | `black-translucent` | |

`scope`, `display`, `orientation`, `dir`, `categories`, the density `icons` map and `extra` manifest members (`shortcuts`, `screenshots`, `id`, ...) are set in `PwaFaviconConfig`.

Icons: `resources/favicon/android-icon-{36,48,72,96,144,192}x….png`, `icon-512x512.png` and `icon-512x512-maskable.png`, plus the favicon set.

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_pwa_favicon::PwaFavicon;

async fn layout(pwa: Inject<PwaFavicon>) -> String {
    // favicon tags + manifest link + theme-color (id="theme-color-meta") + web app metas
    format!("<head>\n{}</head>", pwa.default_head())
}
```

| Call | |
|---|---|
| `default_head()`, `head(manifest_url, theme_color_id, title)` | All tags, escaped; empty id omits it |
| `manifest()`, `icons()` | The manifest as JSON |
| `web_app_meta(title)`, `theme_color()`, `favicon()` | |
| `manifest` | The route handler, to mount yourself with `PWA_ENABLED=false` |

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
