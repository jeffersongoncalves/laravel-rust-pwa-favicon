use laravel::Application;
use laravel::config::Env;
use laravel::testing::MakesHttpRequests;
use laravel_rust_pwa_favicon::{
    Favicon, FaviconConfig, PwaFavicon, PwaFaviconConfig, PwaFaviconServiceProvider,
};
use serde_json::{Value, json};

fn pwa() -> PwaFavicon {
    let mut extra = serde_json::Map::new();
    extra.insert("id".into(), json!("/app"));
    PwaFavicon::new(
        PwaFaviconConfig {
            name: "Acme Store".into(),
            short_name: "Acme".into(),
            theme_color: "#111\"".into(),
            icons: vec![(192, "4.0".into())],
            extra,
            ..PwaFaviconConfig::default()
        },
        Favicon::new(FaviconConfig::default()),
    )
}

#[test]
fn builds_the_manifest() {
    let manifest = pwa().manifest();
    assert_eq!(manifest["name"], "Acme Store");
    assert_eq!(manifest["id"], "/app", "extra members win");
    assert_eq!(
        manifest["icons"],
        json!([
            { "src": "/build/resources/favicon/android-icon-192x192.png", "sizes": "192x192", "type": "image/png", "density": "4.0" },
            { "src": "/build/resources/favicon/icon-512x512.png", "sizes": "512x512", "type": "image/png", "purpose": "any" },
            { "src": "/build/resources/favicon/icon-512x512-maskable.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable" },
        ])
    );
}

#[test]
fn renders_the_head() {
    let pwa = pwa();
    let head = pwa.default_head();
    assert!(
        head.contains("<meta name=\"msapplication-config\""),
        "includes the favicon set"
    );
    assert!(head.contains("<link rel=\"manifest\" href=\"/manifest.json\">"));
    assert!(
        head.contains("<meta name=\"theme-color\" id=\"theme-color-meta\" content=\"#111&quot;\">")
    );
    assert!(head.contains("<meta name=\"apple-mobile-web-app-title\" content=\"Acme\">"));
    let custom = pwa.head("/app.webmanifest", "", Some("Shop"));
    assert!(custom.contains("<meta name=\"theme-color\" content="));
    assert!(custom.contains("content=\"Shop\""));
}

fn app(env: &[(&str, &str)]) -> Application {
    let vars = Env::from_iter::<Vec<(String, String)>>(
        env.iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
    );
    Application::configure()
        .replace_env(vars)
        .with_providers(|providers| {
            providers.add(PwaFaviconServiceProvider);
        })
        .create()
}

#[tokio::test]
async fn serves_the_manifest() {
    let app = app(&[("APP_NAME", "Acme"), ("PWA_THEME_COLOR", "#0f172a")]);
    let response = app.get("/manifest.json").await;
    response
        .assert_ok()
        .assert_header("content-type", "application/manifest+json");
    let manifest: Value = serde_json::from_str(&response.text()).unwrap();
    assert_eq!(
        (manifest["name"].as_str(), manifest["short_name"].as_str()),
        (Some("Acme"), Some("Acme"))
    );
    assert_eq!(manifest["theme_color"], "#0f172a");

    self::app(&[("PWA_ENABLED", "false")])
        .get("/manifest.json")
        .await
        .assert_status(404);
}
