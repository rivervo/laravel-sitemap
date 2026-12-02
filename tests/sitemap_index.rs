mod common;

use common::{fixture, temporary_directory, yesterday};
use laravel::http::IntoResponse;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel_sitemap::SitemapIndex;
use laravel_sitemap::tags::Sitemap;

#[laravel::test(app = common::create)]
async fn it_can_render_an_empty_index(_app: Application) {
    assert_eq!(SitemapIndex::create().render(), fixture("index_empty"));
}

#[laravel::test(app = common::create)]
async fn it_can_write_an_index_to_a_file(_app: Application) {
    let path = temporary_directory().join("test.xml");

    SitemapIndex::create().write_to_file(&path).unwrap();

    assert_eq!(std::fs::read_to_string(path).unwrap(), fixture("index_empty"));
}

#[laravel::test(app = common::create)]
async fn it_can_write_an_index_to_a_storage_disk(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    SitemapIndex::create().write_to_disk("local", "sitemap.xml").await?;

    disk.assert_contents("sitemap.xml", fixture("index_empty")).await;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn an_url_string_can_be_added_to_the_index(_app: Application) {
    assert_eq!(
        SitemapIndex::create().add("/sitemap1.xml").render(),
        fixture("index_url_string")
    );
}

#[laravel::test(app = common::create)]
async fn a_sitemap_object_can_be_added_to_the_index(_app: Application) {
    assert_eq!(
        SitemapIndex::create().add(Sitemap::create("/sitemap1.xml")).render(),
        fixture("index_object")
    );
}

#[laravel::test(app = common::create)]
async fn multiple_sitemaps_can_be_added_to_the_index(_app: Application) {
    let xml = SitemapIndex::create()
        .add(Sitemap::create("/sitemap1.xml"))
        .add(Sitemap::create("/sitemap2.xml"))
        .render();

    assert_eq!(xml, fixture("index_multiple"));
}

#[laravel::test(app = common::create)]
async fn it_can_render_a_sitemap_with_all_its_set_properties(_app: Application) {
    let xml = SitemapIndex::create()
        .add(Sitemap::create("/sitemap1.xml").set_last_modification_date(yesterday()))
        .render();

    assert_eq!(xml, fixture("index_all_properties"));
}

#[laravel::test(app = common::create)]
async fn an_entry_without_url_has_no_loc(_app: Application) {
    assert_eq!(
        SitemapIndex::create().add(Sitemap::create("")).render(),
        fixture("index_empty_url")
    );
}

#[laravel::test(app = common::create)]
async fn it_can_determine_if_it_contains_a_given_sitemap(_app: Application) {
    let mut index = SitemapIndex::create();
    index.add("/sitemap1.xml").add("/sitemap2.xml").add("/sitemap3.xml");

    assert!(index.has_sitemap("/sitemap2.xml"));
}

#[laravel::test(app = common::create)]
async fn it_can_get_a_specific_sitemap(_app: Application) {
    let mut index = SitemapIndex::create();
    index.add("/sitemap1.xml");
    index.add("/sitemap2.xml");

    assert_eq!(index.get_sitemap("/sitemap2.xml").unwrap().url, "/sitemap2.xml");
}

#[laravel::test(app = common::create)]
async fn returns_none_when_getting_a_non_existing_sitemap(_app: Application) {
    let mut index = SitemapIndex::create();
    assert!(index.get_sitemap("/sitemap1.xml").is_none());

    index.add("/sitemap1.xml");

    assert!(index.get_sitemap("/sitemap1.xml").is_some());
    assert!(index.get_sitemap("/sitemap2.xml").is_none());
}

#[laravel::test(app = common::create)]
async fn an_instance_can_return_a_response(app: Application) {
    let response = SitemapIndex::create().add("/sitemap1.xml").into_response();

    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["content-type"], "text/xml");

    app.get("/sitemap_index.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "text/xml")
        .assert_see("<loc>http://localhost/sitemap1.xml</loc>");
}

#[laravel::test(app = common::create)]
async fn it_can_render_a_sitemap_index_with_a_stylesheet(_app: Application) {
    let xml = SitemapIndex::create()
        .set_stylesheet("/sitemap-index.xsl")
        .add("/sitemap1.xml")
        .render();

    assert!(xml.contains("<?xml-stylesheet type=\"text/xsl\" href=\"/sitemap-index.xsl\"?>"));
    assert_eq!(xml, fixture("index_stylesheet"));
}

#[laravel::test(app = common::create)]
async fn it_does_not_render_a_stylesheet_when_not_set(_app: Application) {
    assert!(
        !SitemapIndex::create()
            .add("/sitemap1.xml")
            .render()
            .contains("xml-stylesheet")
    );
}
