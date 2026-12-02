//! Sitemaps and sitemap indexes for Laravel Rust.
//!
//! A community port of [spatie/laravel-sitemap](https://github.com/spatie/laravel-sitemap) by
//! Rivervo, following its version 8.2.0. The XML is byte for byte what the PHP package's views
//! render. See the README for usage.
//!
//! ```ignore
//! use laravel_sitemap::{Sitemap, Url};
//!
//! Sitemap::create()
//!     .add(Url::create("/home").set_priority(0.5))
//!     .add("/contact")
//!     .write_to_file("public/sitemap.xml")?;
//! ```

mod index;
mod render;
mod sitemap;
pub mod tags;

pub use index::SitemapIndex;
pub use sitemap::{Sitemap, Sitemapable, Tags};
pub use tags::{Alternate, Image, IntoDateTime, InvalidVideo, News, Pair, Url, Video};
