#![allow(dead_code)]

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel::time::{Timestamp, ZonedDateTime};
use laravel_sitemap::{Sitemap, SitemapIndex};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_URL", "http://localhost")])
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/sitemap.xml", sitemap);
                route.get("/sitemap_index.xml", sitemap_index);
            });
        })
}

/// A route that returns a sitemap, as `Responsable` does in PHP.
pub async fn sitemap() -> Sitemap {
    let mut sitemap = Sitemap::create();
    sitemap.add("/home");
    sitemap
}

pub async fn sitemap_index() -> SitemapIndex {
    let mut index = SitemapIndex::create();
    index.add("/sitemap1.xml");
    index
}

/// The application, with the clock at 2016-01-01 00:00:00 UTC as in the PHP tests.
pub fn create() -> Application {
    let app = configure().create();
    app.travel_to(now());
    app.freeze_time();
    app
}

pub fn now() -> Timestamp {
    "2016-01-01T00:00:00Z".parse().unwrap()
}

pub fn yesterday() -> ZonedDateTime {
    "2015-12-31T00:00:00+00:00[UTC]".parse().unwrap()
}

/// The XML the PHP package 8.2.0 renders, saved byte for byte in `tests/fixtures`.
pub fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{name}.xml", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

pub fn temporary_directory() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "laravel-sitemap-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
