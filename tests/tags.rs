mod common;

use common::fixture;
use laravel::testing::prelude::*;
use laravel::time::{ToSpan, ZonedDateTime};
use laravel_sitemap::{Alternate, Image, InvalidVideo, News, Sitemap, Url, Video};

#[test]
fn alternate_url_and_locale_can_be_set() {
    let alternate = Alternate::new("defaultUrl", "en").set_url("testUrl").set_locale("nl");

    assert_eq!(alternate.url, "testUrl");
    assert_eq!(alternate.locale, "nl");
}

#[test]
fn url_provides_a_create_method_and_url_can_be_set() {
    assert_eq!(Url::create("testUrl").url, "testUrl");
    assert_eq!(Url::create("defaultUrl").set_url("testUrl").url, "testUrl");
}

#[laravel::test(app = common::create)]
async fn last_modification_date_can_be_set(_app: Application) {
    let date = laravel::now().checked_sub(1.day()).unwrap();

    let url = Url::new("testUrl").set_last_modification_date(&date);

    assert_eq!(url.last_modification_date, Some(date));
}

#[test]
fn priority_can_be_set_and_is_clamped() {
    assert_eq!(Url::new("testUrl").set_priority(0.1).priority, Some(0.1));
    assert_eq!(Url::new("testUrl").set_priority(-0.1).priority, Some(0.0));
    assert_eq!(Url::new("testUrl").set_priority(1.1).priority, Some(1.0));
}

#[test]
fn change_frequency_can_be_set() {
    let url = Url::new("testUrl").set_change_frequency(Url::CHANGE_FREQUENCY_YEARLY);

    assert_eq!(url.change_frequency.as_deref(), Some("yearly"));
}

#[test]
fn alternate_can_be_added() {
    let url = Url::new("testUrl").add_alternate("defaultUrl", "en");

    assert_eq!(url.alternates[0], Alternate::new("defaultUrl", "en"));
}

#[test]
fn url_can_determine_its_type_path_and_segments() {
    assert_eq!(Url::new("testUrl").get_type(), "url");
    assert_eq!(
        Url::create("http://example.com/part1/part2/part3").path(),
        "/part1/part2/part3"
    );
    assert_eq!(Url::create("/part1/part2/part3").path(), "/part1/part2/part3");
    assert_eq!(
        Url::create("/part1/part2/part3").segments(),
        ["part1", "part2", "part3"]
    );
    assert_eq!(
        Url::create("http://example.com/part1/part2/part3").segments(),
        ["part1", "part2", "part3"]
    );
    assert_eq!(
        Url::create("http://example.com/part1/part2/part3").segment(2),
        Some("part2")
    );
    assert_eq!(Url::create("http://example.com/part1/part2/part3").segment(5), None);
}

#[laravel::test(app = common::create)]
async fn xml_has_image(_app: Application) {
    let xml = Sitemap::create()
        .add(
            Url::create("https://localhost")
                .add_image(Image::create("https://localhost/favicon.ico").set_caption("Favicon")),
        )
        .render();

    assert_eq!(xml, fixture("sitemap_image"));

    let xml = Sitemap::create()
        .add(
            Url::create("/home")
                .add_image(
                    Image::create("/img.png")
                        .set_caption("Cap & <b>")
                        .set_geo_location("Baku, AZ")
                        .set_title("Title \"x\"")
                        .set_license("https://lic.example.com"),
                )
                .add_image("/img2.png"),
        )
        .render();

    assert_eq!(xml, fixture("sitemap_image_full"));
}

#[laravel::test(app = common::create)]
async fn xml_has_video_tag(_app: Application) -> Result<(), InvalidVideo> {
    let video = Video::new(
        "https://example.com/image.jpg",
        "My Test Title",
        "My Test Description",
        Some("https://example.com/video.mp4"),
        None,
    )?
    .set_options([("live", "no"), ("family_friendly", "yes")])
    .set_allow([("platform", Video::OPTION_PLATFORM_MOBILE)])
    .set_deny([("restriction", "CA")])
    .set_tags(["tag1", "tag2"]);

    let xml = Sitemap::create()
        .add(Url::create("https://example.com").add_video(video))
        .render();
    assert_eq!(xml, fixture("sitemap_video"));

    let xml = Sitemap::create()
        .add(Url::create("/v").add_video(Video::new(
            "/t.jpg",
            "T & t",
            "D",
            None,
            Some("https://example.com/player?a=1&b=2"),
        )?))
        .render();
    assert_eq!(xml, fixture("sitemap_video_player"));

    let xml = Sitemap::create()
        .add(Url::create("/v").add_video(Video::new("/t.jpg", "T", "D", Some("/c.mp4"), Some("/p"))?))
        .render();
    assert_eq!(xml, fixture("sitemap_video_both"));

    Ok(())
}

#[test]
fn a_video_needs_a_content_or_player_location() {
    assert_eq!(Video::new("/t.jpg", "T", "D", None, None), Err(InvalidVideo));
    assert_eq!(
        InvalidVideo.to_string(),
        "It's required to provide either a Content Location or Player Location"
    );
}

#[test]
fn a_video_keeps_at_most_32_tags() {
    let video = Video::new("/t.jpg", "T", "D", Some("/c.mp4"), None)
        .unwrap()
        .set_tags((0..40).map(|index| index.to_string()));

    assert_eq!(video.tags.len(), 32);
}

#[laravel::test(app = common::create)]
async fn xml_has_news_tag(_app: Application) {
    let news = News::new("News name", "en", "New news article", laravel::now()).set_options([
        ("access", News::OPTION_ACCESS_SUB.to_owned()),
        ("genres", [News::OPTION_GENRES_BLOG, News::OPTION_GENRES_UG].join(", ")),
    ]);

    let xml = Sitemap::create()
        .add(Url::create("https://example.com").add_news(news))
        .render();
    assert_eq!(xml, fixture("sitemap_news"));

    let date: ZonedDateTime = "2021-02-03T04:05:06-05:00[America/New_York]".parse().unwrap();
    let xml = Sitemap::create()
        .add(Url::create("/n").add_news(News::new("N & co", "az", "T", date)))
        .render();
    assert_eq!(xml, fixture("sitemap_news_plain"));
}

#[laravel::test(app = common::create)]
async fn a_url_with_every_tag(_app: Application) {
    let now = laravel::now();
    let xml = Sitemap::create()
        .add(
            Url::create("/all")
                .set_last_modification_date(&now)
                .set_change_frequency(Url::CHANGE_FREQUENCY_DAILY)
                .set_priority(0.8)
                .add_alternate("/tous", "fr")
                .add_image(Image::create("/i.png").set_caption("c"))
                .add_video(Video::new("/t.jpg", "T", "D", Some("/c.mp4"), None).unwrap())
                .add_news(News::new("N", "en", "T", &now)),
        )
        .add("/second")
        .render();

    assert_eq!(xml, fixture("sitemap_everything"));
}
