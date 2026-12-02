//! `Spatie\Sitemap\SitemapIndex`.

use std::path::Path;

use laravel::http::{IntoResponse, Response};

use crate::render;
use crate::sitemap::xml_response;
use crate::tags::Sitemap as SitemapTag;

/// A sitemap index: a `<sitemapindex>` of [`tags::Sitemap`](crate::tags::Sitemap) entries.
///
/// ```ignore
/// use laravel_sitemap::SitemapIndex;
/// use laravel_sitemap::tags::Sitemap;
///
/// SitemapIndex::create()
///     .add("/pages_sitemap.xml")
///     .add(Sitemap::create("/posts_sitemap.xml").set_last_modification_date(yesterday))
///     .write_to_file("public/sitemap.xml")?;
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SitemapIndex {
    tags: Vec<SitemapTag>,
    stylesheet_url: Option<String>,
}

impl SitemapIndex {
    /// An empty index.
    pub fn create() -> Self {
        Self::default()
    }

    /// The same as [`SitemapIndex::create`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `<?xml-stylesheet type="text/xsl" href="..."?>`.
    pub fn set_stylesheet(&mut self, url: impl Into<String>) -> &mut Self {
        self.stylesheet_url = Some(url.into());
        self
    }

    /// Adds a sitemap: a URL string, last modified now, or a
    /// [`tags::Sitemap`](crate::tags::Sitemap).
    ///
    /// # Panics
    ///
    /// A URL string panics outside an application context, which gives the current time.
    pub fn add(&mut self, tag: impl Into<SitemapTag>) -> &mut Self {
        self.tags.push(tag.into());
        self
    }

    /// The entries, in the order they were added.
    pub fn get_tags(&self) -> &[SitemapTag] {
        &self.tags
    }

    /// The first entry with this exact URL.
    pub fn get_sitemap(&self, url: &str) -> Option<&SitemapTag> {
        self.tags.iter().find(|tag| tag.url == url)
    }

    /// Whether an entry has this exact URL.
    pub fn has_sitemap(&self, url: &str) -> bool {
        self.get_sitemap(url).is_some()
    }

    /// The XML of the index, the same as the PHP package's view renders.
    ///
    /// # Panics
    ///
    /// Panics outside an application context, which gives the URL of the application.
    pub fn render(&self) -> String {
        render::index(&self.tags, self.stylesheet_url.as_deref())
    }

    /// Writes the index to `path`.
    ///
    /// # Errors
    ///
    /// Fails when the file can't be written.
    pub fn write_to_file(&self, path: impl AsRef<Path>) -> std::io::Result<&Self> {
        std::fs::write(path, self.render())?;
        Ok(self)
    }

    /// Writes the index to `path` on a disk of the application's file storage.
    ///
    /// # Errors
    ///
    /// Fails when the disk isn't configured or the file can't be written.
    pub async fn write_to_disk(&self, disk: &str, path: &str) -> laravel::Result<&Self> {
        laravel::storage::disk(disk)?.put(path, self.render()).await?;
        Ok(self)
    }

    /// A `200` response with the XML and `Content-Type: text/xml`.
    pub fn to_response(&self) -> Response {
        xml_response(self.render())
    }
}

impl IntoResponse for SitemapIndex {
    fn into_response(self) -> Response {
        self.to_response()
    }
}

impl IntoResponse for &SitemapIndex {
    fn into_response(self) -> Response {
        self.to_response()
    }
}

impl IntoResponse for &mut SitemapIndex {
    fn into_response(self) -> Response {
        self.to_response()
    }
}
