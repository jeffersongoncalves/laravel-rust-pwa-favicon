//! PWA favicon set for Laravel for Rust, on top of
//! [laravel-rust-favicon](https://github.com/jeffersongoncalves/laravel-rust-favicon): a
//! `/manifest.json` web app manifest whose icons come from the Vite build, plus the manifest
//! link, `theme-color` and Apple web app `<head>` tags.

use laravel::config::{Config, Env};
use laravel::container::{Inject, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::http::{IntoResponse, Response};
pub use laravel_rust_favicon::{Favicon, FaviconConfig};
use serde_json::{Map, Value, json};

/// Package config. `PWA_*` env vars set the common fields; set the rest in code.
#[derive(Debug, Clone, PartialEq)]
pub struct PwaFaviconConfig {
    /// Registers `/manifest.json`, `PWA_ENABLED`, default true.
    pub enabled: bool,
    /// `PWA_NAME`, default `APP_NAME` (else `Laravel`).
    pub name: String,
    /// `PWA_SHORT_NAME`, default the name.
    pub short_name: String,
    /// `PWA_DESCRIPTION`.
    pub description: String,
    /// `PWA_START_URL`, default `/?source=pwa` (tells installs apart in analytics).
    pub start_url: String,
    pub scope: String,
    /// `standalone`, `fullscreen`, `minimal-ui`, `browser`.
    pub display: String,
    pub orientation: String,
    /// `PWA_THEME_COLOR`, default `#ffffff`.
    pub theme_color: String,
    /// `PWA_BACKGROUND_COLOR`, default `#ffffff`.
    pub background_color: String,
    /// `PWA_LANG`, default `en`.
    pub lang: String,
    pub dir: String,
    pub categories: Vec<String>,
    /// Android density icons: `(size, density)` → `resources/favicon/android-icon-{size}x{size}.png`.
    /// The 512 master and maskable icons are always added.
    pub icons: Vec<(u32, String)>,
    /// `PWA_STATUS_BAR_STYLE`, default `black-translucent`.
    pub apple_status_bar_style: String,
    /// Extra manifest members (`id`, `shortcuts`, `screenshots`, ...), merged last.
    pub extra: Map<String, Value>,
}

impl Default for PwaFaviconConfig {
    fn default() -> Self {
        let densities = [
            (36, "0.75"),
            (48, "1.0"),
            (72, "1.5"),
            (96, "2.0"),
            (144, "3.0"),
            (192, "4.0"),
        ];
        Self {
            enabled: true,
            name: "Laravel".into(),
            short_name: "Laravel".into(),
            description: "A Progressive Web App built with Laravel.".into(),
            start_url: "/?source=pwa".into(),
            scope: "/".into(),
            display: "standalone".into(),
            orientation: "any".into(),
            theme_color: "#ffffff".into(),
            background_color: "#ffffff".into(),
            lang: "en".into(),
            dir: "ltr".into(),
            categories: vec!["productivity".into()],
            icons: densities
                .iter()
                .map(|(size, density)| (*size, (*density).to_owned()))
                .collect(),
            apple_status_bar_style: "black-translucent".into(),
            extra: Map::new(),
        }
    }
}

fn esc(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// The PWA manifest and head tags.
#[derive(Debug, Clone, Default)]
pub struct PwaFavicon {
    config: PwaFaviconConfig,
    favicon: Favicon,
}

impl PwaFavicon {
    #[must_use]
    pub const fn new(config: PwaFaviconConfig, favicon: Favicon) -> Self {
        Self { config, favicon }
    }

    #[must_use]
    pub const fn favicon(&self) -> &Favicon {
        &self.favicon
    }

    #[must_use]
    pub fn theme_color(&self) -> &str {
        &self.config.theme_color
    }

    /// `(name, content)` of the web app metas; `title` defaults to the short name.
    #[must_use]
    pub fn web_app_meta(&self, title: Option<&str>) -> Vec<(&'static str, String)> {
        let title = title
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
            .or_else(|| Some(self.config.short_name.clone()).filter(|t| !t.is_empty()))
            .unwrap_or_else(|| self.config.name.clone());
        vec![
            ("mobile-web-app-capable", "yes".into()),
            ("apple-mobile-web-app-capable", "yes".into()),
            ("apple-mobile-web-app-title", title),
            (
                "apple-mobile-web-app-status-bar-style",
                self.config.apple_status_bar_style.clone(),
            ),
        ]
    }

    /// The manifest `icons[]`: density icons, then the 512 master and maskable variant.
    #[must_use]
    pub fn icons(&self) -> Vec<Value> {
        let asset = |file: &str| self.favicon.asset(&format!("resources/favicon/{file}"));
        let mut icons: Vec<Value> = self
            .config
            .icons
            .iter()
            .map(|(size, density)| {
                json!({
                    "src": asset(&format!("android-icon-{size}x{size}.png")),
                    "sizes": format!("{size}x{size}"),
                    "type": "image/png",
                    "density": density,
                })
            })
            .collect();
        for (file, purpose) in [
            ("icon-512x512.png", "any"),
            ("icon-512x512-maskable.png", "maskable"),
        ] {
            icons.push(json!({ "src": asset(file), "sizes": "512x512", "type": "image/png", "purpose": purpose }));
        }
        icons
    }

    /// The web app manifest.
    #[must_use]
    pub fn manifest(&self) -> Value {
        let c = &self.config;
        let mut manifest = json!({
            "name": c.name,
            "short_name": c.short_name,
            "description": c.description,
            "start_url": c.start_url,
            "scope": c.scope,
            "display": c.display,
            "orientation": c.orientation,
            "theme_color": c.theme_color,
            "background_color": c.background_color,
            "lang": c.lang,
            "dir": c.dir,
            "categories": c.categories,
            "icons": self.icons(),
            "id": "/",
        });
        if let Value::Object(map) = &mut manifest {
            map.extend(c.extra.clone());
        }
        manifest
    }

    /// Every PWA `<head>` tag: the favicon set, the manifest link, `theme-color` (with
    /// `theme_color_id` as its id unless empty, for live light/dark switches) and the web app
    /// metas.
    #[must_use]
    pub fn head(&self, manifest_url: &str, theme_color_id: &str, title: Option<&str>) -> String {
        let mut html = self.favicon.head();
        html.push_str(&format!(
            "<link rel=\"manifest\" href=\"{}\">\n",
            esc(manifest_url)
        ));
        let id = if theme_color_id.is_empty() {
            String::new()
        } else {
            format!(" id=\"{}\"", esc(theme_color_id))
        };
        html.push_str(&format!(
            "<meta name=\"theme-color\"{id} content=\"{}\">\n",
            esc(self.theme_color())
        ));
        for (name, content) in self.web_app_meta(title) {
            html.push_str(&format!(
                "<meta name=\"{name}\" content=\"{}\">\n",
                esc(&content)
            ));
        }
        html
    }

    /// [`head`](Self::head) with `/manifest.json`, id `theme-color-meta` and the short name.
    #[must_use]
    pub fn default_head(&self) -> String {
        self.head("/manifest.json", "theme-color-meta", None)
    }
}

/// `GET /manifest.json`.
pub async fn manifest(pwa: Inject<PwaFavicon>) -> Response {
    pwa.manifest()
        .to_string()
        .with_headers([("content-type", "application/manifest+json")])
}

/// Reads `PWA_*`, registers [`PwaFavicon`] (with the [`FaviconConfig`] of
/// `FaviconServiceProvider`, or its defaults) and, when enabled, `/manifest.json`.
pub struct PwaFaviconServiceProvider;

impl ServiceProvider for PwaFaviconServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = PwaFaviconConfig::default();
        let filled = |key: &str| env.get::<String>(key).filter(|v| !v.is_empty());
        let name = filled("PWA_NAME")
            .or_else(|| filled("APP_NAME"))
            .unwrap_or(defaults.name.clone());
        config.set(PwaFaviconConfig {
            enabled: env.get("PWA_ENABLED").unwrap_or(true),
            short_name: filled("PWA_SHORT_NAME").unwrap_or_else(|| name.clone()),
            name,
            description: filled("PWA_DESCRIPTION").unwrap_or(defaults.description.clone()),
            start_url: filled("PWA_START_URL").unwrap_or(defaults.start_url.clone()),
            theme_color: filled("PWA_THEME_COLOR").unwrap_or(defaults.theme_color.clone()),
            background_color: filled("PWA_BACKGROUND_COLOR")
                .unwrap_or(defaults.background_color.clone()),
            lang: filled("PWA_LANG").unwrap_or(defaults.lang.clone()),
            apple_status_bar_style: filled("PWA_STATUS_BAR_STYLE")
                .unwrap_or(defaults.apple_status_bar_style.clone()),
            ..defaults
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<PwaFaviconConfig>().clone();
        let favicon = Favicon::new(
            app.config()
                .get::<FaviconConfig>()
                .cloned()
                .unwrap_or_default(),
        );
        let enabled = config.enabled;
        app.instance(PwaFavicon::new(config, favicon));
        if enabled {
            app.routing().routes(|route| {
                route.get("/manifest.json", manifest);
            });
        }
    }
}
