# Laravel Sitemap for Laravel Rust

`laravel-sitemap` is a port of [spatie/laravel-sitemap](https://github.com/spatie/laravel-sitemap) to [Laravel Rust](https://crates.io/crates/laravel-rust). It creates sitemaps and sitemap indexes, with alternates, images, videos, and news tags:

```rust
use laravel_sitemap::{Sitemap, Url};

Sitemap::create()
    .add(Url::create("/home"))
    .add(Url::create("/contact"))
    .write_to_file("public/sitemap.xml")?;
```

> [!NOTE]
> This is a community port maintained by [Rivervo](https://github.com/rivervo). It is not an official package of [Spatie](https://spatie.be), who wrote and maintain the original. It follows **spatie/laravel-sitemap 8.2.0**: the XML is byte for byte what the PHP package's views render, and the API is the same, with Rust naming.

- [Installation](#installation)
- [Creating a sitemap](#creating-a-sitemap)
- [Adding alternates, images, videos, and news](#adding-alternates-images-videos-and-news)
- [Models and other values: `Sitemapable`](#models-and-other-values-sitemapable)
- [Writing, storing, and serving a sitemap](#writing-storing-and-serving-a-sitemap)
- [Large sitemaps](#large-sitemaps)
- [Stylesheets](#stylesheets)
- [Sorting and looking up URLs](#sorting-and-looking-up-urls)
- [Sitemap indexes](#sitemap-indexes)
- [Not yet ported (planned for a later release)](#not-yet-ported-planned-for-a-later-release)
- [Differences from the PHP package](#differences-from-the-php-package)
- [Testing](#testing)
- [License](#license)

## Installation

Add the crate to your application:

```shell
cargo add laravel-sitemap
```

This version has no service provider, configuration, or migrations to register: the PHP package's configuration only serves the crawler, which isn't ported yet (see [Not yet ported](#not-yet-ported-planned-for-a-later-release)). Relative URLs become absolute with `laravel::url::to`, so set `APP_URL` for sitemaps built outside a request, such as in a console command or a scheduled task:

```ini
APP_URL=https://example.com
```

## Creating a sitemap

```rust
use laravel::time::ToSpan;
use laravel_sitemap::{Sitemap, Url};

Sitemap::create()
    .add(
        Url::create("/home")
            .set_last_modification_date(laravel::now().checked_sub(1.day())?)
            .set_change_frequency(Url::CHANGE_FREQUENCY_YEARLY)
            .set_priority(0.1),
    )
    .add("/contact")
    .write_to_file("public/sitemap.xml")?;
```

`add` takes a URL string, a `Url`, a [`Sitemapable`](#models-and-other-values-sitemapable) value, or a `Vec` or array of them. Blank strings, and tags equal to a tag already added, are skipped; when two tags have the same URL, the first one is rendered. Relative URLs render as absolute URLs of your application, like Laravel's `url()` helper.

The change frequencies are `Url::CHANGE_FREQUENCY_ALWAYS`, `HOURLY`, `DAILY`, `WEEKLY`, `MONTHLY`, `YEARLY`, and `NEVER`. The priority is clamped between `0.0` and `1.0`. A date is a `ZonedDateTime`, which keeps its timezone in the XML, or a `Timestamp`, written in UTC.

## Adding alternates, images, videos, and news

```rust
use laravel_sitemap::{Image, News, Url, Video};

Url::create("/en")
    .add_alternate("/fr", "fr")
    .add_image("/images/home.png")
    .add_image(
        Image::create("/images/logo.png")
            .set_caption("Logo")
            .set_geo_location("Baku")
            .set_title("Our logo")
            .set_license("https://example.com/license"),
    )
    .add_video(
        Video::new("/thumb.jpg", "Title", "Description", Some("/video.mp4"), None)?
            .set_options([("live", Video::OPTION_NO), ("family_friendly", Video::OPTION_YES)])
            .set_allow([("platform", Video::OPTION_PLATFORM_MOBILE)])
            .set_deny([("restriction", "CA")])
            .set_tags(["tag1", "tag2"]),
    )
    .add_news(
        News::new("News name", "en", "New news article", laravel::now())
            .set_options([("access", News::OPTION_ACCESS_SUB)]),
    );
```

`Video::new` fails with `InvalidVideo` when neither a content location nor a player location is given, like the PHP constructor. A video keeps at most 32 tags.

## Models and other values: `Sitemapable`

Implement `Sitemapable` to add a model directly. It returns a `Url`, a string, or several of them:

```rust
use laravel_sitemap::{Sitemap, Sitemapable, Tags, Url};

impl Sitemapable for Post {
    fn to_sitemap_tag(&self) -> Tags {
        Url::create(format!("/posts/{}", self.slug))
            .set_last_modification_date(self.updated_at)
            .into()
    }
}

let posts = Post::query().get().await?;

Sitemap::create()
    .add(&post)
    .add(posts.as_slice())
    .write_to_file("public/sitemap.xml")?;
```

## Writing, storing, and serving a sitemap

```rust
// A file...
sitemap.write_to_file("public/sitemap.xml")?;

// A disk of the application's file storage...
sitemap.write_to_disk("public", "sitemap.xml").await?;
```

`Sitemap` and `SitemapIndex` implement `IntoResponse`, so a handler can return one. The response has `Content-Type: text/xml`:

```rust
pub async fn sitemap() -> Sitemap {
    let mut sitemap = Sitemap::create();
    sitemap.add("/home");
    sitemap
}
```

`render()` returns the XML as a string, and `to_response()` returns the response.

## Large sitemaps

With `max_tags_per_sitemap`, a sitemap with more tags is split when it's written: `sitemap.xml` becomes a sitemap index of `sitemap_0.xml`, `sitemap_1.xml`, and so on:

```rust
Sitemap::create()
    .max_tags_per_sitemap(50_000)
    .add(urls)
    .write_to_file("public/sitemap.xml")?;
```

## Stylesheets

```rust
Sitemap::create()
    .set_stylesheet("/sitemap.xsl")
    .add("/home")
    .write_to_file("public/sitemap.xml")?;
```

Split sitemaps and their index get the stylesheet too. `SitemapIndex` has `set_stylesheet` as well.

## Sorting and looking up URLs

```rust
sitemap.sort();                 // By URL, uppercase first, like PHP's sort()
sitemap.has_url("/home");       // true
sitemap.get_url("/home");       // Some(&Url)
sitemap.get_tags();             // &[Url]
```

## Sitemap indexes

```rust
use laravel_sitemap::SitemapIndex;
use laravel_sitemap::tags::Sitemap;

SitemapIndex::create()
    .add("/pages_sitemap.xml")
    .add(Sitemap::create("/posts_sitemap.xml").set_last_modification_date(yesterday))
    .write_to_file("public/sitemap.xml")?;
```

An entry added as a string is last modified now. `has_sitemap`, `get_sitemap`, `write_to_disk`, and `to_response` work as on a sitemap.

## Not yet ported (planned for a later release)

- **Generating a sitemap by crawling a site**: `SitemapGenerator::create($url)` with `should_crawl`, `has_crawled`, `set_concurrency`, `set_maximum_crawl_count`, `max_tags_per_sitemap`, `configure_crawler`, grouping a crawl into several sitemaps with `write_to_file(closure)` and `sitemap_index_path`, robots.txt handling, crawl profiles (`config('sitemap.crawl_profile')`), and the `sitemap` configuration (`guzzle_options`, `crawl_profile`). It needs a port of spatie/crawler.
- **Executing JavaScript while crawling** (`execute_javascript`, `chrome_binary_path`): it needs a headless Chrome, as Browsershot does in PHP.
- **Overridable views**: the PHP package renders Blade views that an application can publish and change. This port writes the same XML in Rust, so the output can't be changed through views.

## Differences from the PHP package

- **Visibility on disks**: PHP's `writeToDisk($disk, $path, $public = false)` sets each file's visibility. Laravel Rust's file storage has no per-file visibility (a disk's files share the disk's visibility), so `write_to_disk(disk, path)` has no visibility argument.
- **Optional arguments**: Rust has no default arguments. `addImage($url, $caption, ...)` is `add_image("/url")` or `add_image(Image::create("/url").set_caption(..))`; `addVideo(...)` is `add_video(Video::new(..)?.set_options(..))`; `addNews(..., $options)` is `add_news(News::new(..).set_options(..))`. Options are ordered `(name, value)` pairs instead of PHP arrays.
- **`Url::segments($index)`** is split in two: `segments()` returns all segments and `segment(index)` one, counting from 1.
- **Exceptions**: an invalid video is `Err(InvalidVideo)`; writing a file returns an error instead of a PHP warning.
- **Mutation**: `Sitemap` and `SitemapIndex` change in place (`&mut self`), as PHP objects do; tags (`Url`, `Image`, `Video`, `News`, `tags::Sitemap`) are builder values that setters return.
- Rendering needs the application (for `url()` and the clock), as in PHP; it panics outside an application context.

## Testing

```shell
cargo test
```

The tests port the PHP package's suite for sitemaps, indexes, and tags, and compare the output byte for byte with XML rendered by the PHP package 8.2.0 (`tests/fixtures`).

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
