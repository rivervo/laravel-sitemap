mod common;

use common::{fixture, temporary_directory, yesterday};
use laravel::http::IntoResponse;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel_sitemap::{Sitemap, Sitemapable, Tags, Url};

#[laravel::test(app = common::create)]
async fn it_can_render_an_empty_sitemap(_app: Application) {
    assert_eq!(Sitemap::create().render(), fixture("sitemap_empty"));
}

#[laravel::test(app = common::create)]
async fn it_can_write_a_sitemap_to_a_file(_app: Application) {
    let path = temporary_directory().join("test.xml");

    Sitemap::create().write_to_file(&path).unwrap();

    assert_eq!(std::fs::read_to_string(path).unwrap(), fixture("sitemap_empty"));
}

#[laravel::test(app = common::create)]
async fn it_can_write_a_sitemap_to_a_storage_disk(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    Sitemap::create().write_to_disk("local", "sitemap.xml").await?;

    disk.assert_contents("sitemap.xml", fixture("sitemap_empty")).await;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn an_url_string_can_be_added_to_the_sitemap(_app: Application) {
    assert_eq!(Sitemap::create().add("/home").render(), fixture("sitemap_url_string"));
}

#[laravel::test(app = common::create)]
async fn an_empty_string_cannot_be_added_to_the_sitemap(_app: Application) {
    assert_eq!(
        Sitemap::create().add("").add("  ").render(),
        fixture("sitemap_empty_strings")
    );
}

#[laravel::test(app = common::create)]
async fn an_url_cannot_be_added_twice_to_the_sitemap(_app: Application) {
    assert_eq!(
        Sitemap::create().add("/home").add("/home").render(),
        fixture("sitemap_twice")
    );
}

#[laravel::test(app = common::create)]
async fn an_url_with_an_alternate_can_be_added_to_the_sitemap(_app: Application) {
    let url = Url::create("/home")
        .add_alternate("/thuis", "nl")
        .add_alternate("/maison", "fr");

    assert_eq!(Sitemap::create().add(url).render(), fixture("sitemap_alternate"));
    assert_eq!(
        Sitemap::create()
            .add(Url::create("/home").add_alternate("/x", ""))
            .render(),
        fixture("sitemap_alternate_no_locale")
    );
}

#[laravel::test(app = common::create)]
async fn an_url_object_can_be_added_to_the_sitemap(_app: Application) {
    assert_eq!(
        Sitemap::create().add(Url::create("/home")).render(),
        fixture("sitemap_url_string")
    );
}

#[laravel::test(app = common::create)]
async fn multiple_urls_can_be_added_to_the_sitemap(_app: Application) {
    let xml = Sitemap::create()
        .add(Url::create("/home"))
        .add(Url::create("/contact"))
        .render();

    assert_eq!(xml, fixture("sitemap_multiple"));
}

#[laravel::test(app = common::create)]
async fn it_can_render_an_url_with_all_its_set_properties(_app: Application) {
    let xml = Sitemap::create()
        .add(
            Url::create("/home")
                .set_last_modification_date(yesterday())
                .set_change_frequency(Url::CHANGE_FREQUENCY_YEARLY)
                .set_priority(0.1),
        )
        .render();

    assert_eq!(xml, fixture("sitemap_all_properties"));
}

#[laravel::test(app = common::create)]
async fn it_can_render_an_url_with_priority_0(_app: Application) {
    let xml = Sitemap::create()
        .add(
            Url::create("/home")
                .set_last_modification_date(yesterday())
                .set_change_frequency(Url::CHANGE_FREQUENCY_YEARLY)
                .set_priority(0.0),
        )
        .render();

    assert_eq!(xml, fixture("sitemap_priority_0"));
}

#[laravel::test(app = common::create)]
async fn priorities_are_rounded_like_php(_app: Application) {
    let mut sitemap = Sitemap::create();

    for (index, priority) in [
        0.15, 0.25, 0.35, 0.05, 0.55, 0.45, 0.95, 1.0, 0.123, 0.5, 0.75, 0.85, 0.65, 2.0, -1.0,
    ]
    .into_iter()
    .enumerate()
    {
        sitemap.add(Url::create(format!("/p{index}")).set_priority(priority));
    }

    assert_eq!(sitemap.render(), fixture("sitemap_priorities"));
}

#[laravel::test(app = common::create)]
async fn dates_keep_their_timezone(_app: Application) {
    let date: laravel::time::ZonedDateTime = "2020-05-06T07:08:09+04:00[Asia/Baku]".parse().unwrap();

    assert_eq!(
        Sitemap::create()
            .add(Url::create("/home").set_last_modification_date(date))
            .render(),
        fixture("sitemap_timezone")
    );
}

#[laravel::test(app = common::create)]
async fn urls_are_made_absolute_and_escaped_like_the_url_helper(_app: Application) {
    let xml = Sitemap::create()
        .add([
            "/",
            "https://example.com/a?b=1&c=2",
            "/q?x=y",
            "mailto:a@b.c",
            "blog/post/",
            "//cdn.example.com/x",
            "/it's \"<quoted>\"",
        ])
        .render();

    assert_eq!(xml, fixture("sitemap_urls_kinds"));
    assert_eq!(
        Sitemap::create().add(Url::create("")).render(),
        fixture("sitemap_empty_url_object")
    );
}

#[laravel::test(app = common::create)]
async fn it_can_determine_if_it_contains_a_given_url(_app: Application) {
    let mut sitemap = Sitemap::create();
    sitemap.add("/page1").add("/page2").add("/page3");

    assert!(sitemap.has_url("/page2"));
}

#[laravel::test(app = common::create)]
async fn it_can_get_a_specific_url(_app: Application) {
    let mut sitemap = Sitemap::create();
    sitemap.add("/page1");
    sitemap.add("/page2");

    assert_eq!(sitemap.get_url("/page2").unwrap().url, "/page2");
}

#[laravel::test(app = common::create)]
async fn returns_none_when_getting_a_non_existing_url(_app: Application) {
    let mut sitemap = Sitemap::create();
    assert!(sitemap.get_url("/page1").is_none());

    sitemap.add("/page1");

    assert!(sitemap.get_url("/page1").is_some());
    assert!(sitemap.get_url("/page2").is_none());
}

#[laravel::test(app = common::create)]
async fn a_url_object_cannot_be_added_twice_to_the_sitemap(_app: Application) {
    let xml = Sitemap::create()
        .add(Url::create("/home"))
        .add(Url::create("/home"))
        .render();

    assert_eq!(xml, fixture("sitemap_twice"));
}

#[laravel::test(app = common::create)]
async fn an_instance_can_return_a_response(_app: Application) {
    let mut sitemap = Sitemap::create();
    sitemap.add(Url::create("/home"));

    let response = sitemap.into_response();

    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["content-type"], "text/xml");
}

#[laravel::test(app = common::create)]
async fn a_route_can_return_the_sitemap(app: Application) {
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "text/xml")
        .assert_see("<loc>http://localhost/home</loc>");
}

#[laravel::test(app = common::create)]
async fn multiple_urls_can_be_added_in_one_call(_app: Application) {
    let xml = Sitemap::create()
        .add(vec![
            Tags::from(Url::create("/")),
            "/home".into(),
            Url::create("/home").into(),
        ])
        .render();

    assert_eq!(xml, fixture("sitemap_one_call"));
}

struct Page(&'static str);

impl Sitemapable for Page {
    fn to_sitemap_tag(&self) -> Tags {
        self.0.into()
    }
}

struct Post;

impl Sitemapable for Post {
    fn to_sitemap_tag(&self) -> Tags {
        Url::create("/home").into()
    }
}

struct Posts;

impl Sitemapable for Posts {
    fn to_sitemap_tag(&self) -> Tags {
        vec![Tags::from("blog/post-1"), Url::create("/blog/post-2").into()].into()
    }
}

#[laravel::test(app = common::create)]
async fn sitemapable_object_with_empty_string_cannot_be_added(_app: Application) {
    let xml = Sitemap::create().add(&Page("")).add(&Page("  ")).render();

    assert_eq!(xml, fixture("sitemap_empty"));
}

#[laravel::test(app = common::create)]
async fn sitemapable_object_can_be_added(_app: Application) {
    let xml = Sitemap::create().add(&Page("/")).add(&Post).add(&Posts).render();

    assert!(xml.contains("<loc>http://localhost</loc>"));
    assert!(xml.contains("<loc>http://localhost/home</loc>"));
    assert!(xml.contains("<loc>http://localhost/blog/post-1</loc>"));
    assert!(xml.contains("<loc>http://localhost/blog/post-2</loc>"));
    assert_eq!(Sitemap::create().add(&Posts).render(), fixture("sitemap_sitemapable"));
}

#[laravel::test(app = common::create)]
async fn sitemapable_objects_can_be_added(_app: Application) {
    let pages = vec![Page("blog/post-1"), Page("blog/post-2"), Page("blog/post-3")];

    let xml = Sitemap::create().add(pages.as_slice()).render();

    assert!(xml.contains("http://localhost/blog/post-1"));
    assert!(xml.contains("http://localhost/blog/post-2"));
    assert!(xml.contains("http://localhost/blog/post-3"));
}

#[laravel::test(app = common::create)]
async fn it_can_render_a_sitemap_with_a_stylesheet(_app: Application) {
    let xml = Sitemap::create().set_stylesheet("/sitemap.xsl").add("/home").render();

    assert!(xml.contains("<?xml-stylesheet type=\"text/xsl\" href=\"/sitemap.xsl\"?>"));
    assert_eq!(xml, fixture("sitemap_stylesheet"));
    assert_eq!(
        Sitemap::create()
            .set_stylesheet("/s.xsl?a=1&b=\"2\"")
            .add("/home")
            .render(),
        fixture("sitemap_stylesheet_escaped")
    );
}

#[laravel::test(app = common::create)]
async fn it_does_not_render_a_stylesheet_when_not_set(_app: Application) {
    assert!(!Sitemap::create().add("/home").render().contains("xml-stylesheet"));
}

#[laravel::test(app = common::create)]
async fn it_can_split_a_sitemap_into_multiple_files_with_an_index(_app: Application) {
    let dir = temporary_directory();

    Sitemap::create()
        .set_stylesheet("/sitemap.xsl")
        .max_tags_per_sitemap(2)
        .add("/page1")
        .add("/page2")
        .add("/page3")
        .add("/page4")
        .add("/page5")
        .write_to_file(dir.join("sitemap.xml"))
        .unwrap();

    for name in ["sitemap", "sitemap_0", "sitemap_1", "sitemap_2"] {
        assert_eq!(
            std::fs::read_to_string(dir.join(format!("{name}.xml"))).unwrap(),
            fixture(&format!("split/{name}")),
            "{name}"
        );
    }
}

#[laravel::test(app = common::create)]
async fn it_does_not_split_when_tag_count_is_within_the_limit(_app: Application) {
    let path = temporary_directory().join("sitemap.xml");

    Sitemap::create()
        .max_tags_per_sitemap(10)
        .add("/page1")
        .add("/page2")
        .write_to_file(&path)
        .unwrap();

    let content = std::fs::read_to_string(path).unwrap();

    assert!(content.contains("<urlset"));
    assert!(!content.contains("<sitemapindex"));
}

#[laravel::test(app = common::create)]
async fn it_can_split_a_sitemap_when_writing_to_disk(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    Sitemap::create()
        .max_tags_per_sitemap(2)
        .add("/page1")
        .add("/page2")
        .add("/page3")
        .write_to_disk("local", "sitemap.xml")
        .await?;

    disk.assert_exists("sitemap.xml").await;
    disk.assert_exists("sitemap_0.xml").await;
    disk.assert_exists("sitemap_1.xml").await;

    let index = String::from_utf8(storage::disk("local")?.get("sitemap.xml").await?.to_vec()).unwrap();
    assert!(index.contains("<sitemapindex"));
    assert!(index.contains("<loc>http://localhost/sitemap_0.xml</loc>"));

    Ok(())
}

fn urls(sitemap: &Sitemap) -> Vec<&str> {
    sitemap.get_tags().iter().map(|tag| tag.url.as_str()).collect()
}

#[laravel::test(app = common::create)]
async fn it_can_sort_urls_alphabetically(_app: Application) {
    let mut sitemap = Sitemap::create();
    sitemap.add("/zebra").add("/apple").add("/monkey").add("/banana").sort();

    assert_eq!(urls(&sitemap), ["/apple", "/banana", "/monkey", "/zebra"]);
}

#[laravel::test(app = common::create)]
async fn it_can_sort_an_empty_sitemap_without_errors(_app: Application) {
    let mut sitemap = Sitemap::create();
    sitemap.sort();

    assert!(sitemap.get_tags().is_empty());
}

#[laravel::test(app = common::create)]
async fn it_renders_sorted_urls_in_correct_order(_app: Application) {
    let xml = Sitemap::create()
        .add("/zoo")
        .add("/about")
        .add("/contact")
        .add("/blog")
        .sort()
        .render();

    let position = |path: &str| xml.find(path).unwrap();
    assert!(position("/about") < position("/blog"));
    assert!(position("/blog") < position("/contact"));
    assert!(position("/contact") < position("/zoo"));
}

#[laravel::test(app = common::create)]
async fn it_can_sort_url_objects_with_different_properties(_app: Application) {
    let mut sitemap = Sitemap::create();
    sitemap
        .add(Url::create("/zoo").set_priority(1.0))
        .add(Url::create("/about").set_priority(0.5))
        .add(Url::create("/blog").set_change_frequency(Url::CHANGE_FREQUENCY_DAILY))
        .sort();

    assert_eq!(urls(&sitemap), ["/about", "/blog", "/zoo"]);
}

#[laravel::test(app = common::create)]
async fn it_sorts_urls_case_sensitively_with_uppercase_first(_app: Application) {
    let mut sitemap = Sitemap::create();
    sitemap.add("/Zebra").add("/apple").add("/BANANA").sort();

    assert_eq!(urls(&sitemap), ["/BANANA", "/Zebra", "/apple"]);
}
