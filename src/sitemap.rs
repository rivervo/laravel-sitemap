//! `Spatie\Sitemap\Sitemap`.

use std::cmp::Ordering;
use std::path::Path;

use laravel::http::{IntoResponse, Response};

use crate::index::SitemapIndex;
use crate::render;
use crate::tags::Url;

/// A model or another value that knows its sitemap tags: `Spatie\Sitemap\Contracts\Sitemapable`.
///
/// ```ignore
/// impl Sitemapable for Post {
///     fn to_sitemap_tag(&self) -> Tags {
///         Url::create(format!("/posts/{}", self.slug))
///             .set_last_modification_date(self.updated_at)
///             .into()
///     }
/// }
///
/// Sitemap::create().add(&post).add(&posts).write_to_file("public/sitemap.xml")?;
/// ```
pub trait Sitemapable {
    /// The tag of the value: a [`Url`], a string, or several of them (`Url|string|array`).
    fn to_sitemap_tag(&self) -> Tags;
}

/// What [`Sitemap::add`] accepts: a URL string, a [`Url`], a [`Sitemapable`] value, or any number
/// of them. `string|Url|Sitemapable|iterable` in PHP.
#[derive(Debug, Clone, PartialEq)]
pub enum Tags {
    /// A URL string. A blank one isn't added.
    String(String),
    /// A tag.
    Url(Url),
    /// Several tags.
    Many(Vec<Tags>),
}

impl From<&str> for Tags {
    fn from(url: &str) -> Self {
        Self::String(url.to_owned())
    }
}

impl From<String> for Tags {
    fn from(url: String) -> Self {
        Self::String(url)
    }
}

impl From<&String> for Tags {
    fn from(url: &String) -> Self {
        Self::String(url.clone())
    }
}

impl From<Url> for Tags {
    fn from(url: Url) -> Self {
        Self::Url(url)
    }
}

impl<T: Into<Tags>> From<Vec<T>> for Tags {
    fn from(tags: Vec<T>) -> Self {
        Self::Many(tags.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Tags>, const N: usize> From<[T; N]> for Tags {
    fn from(tags: [T; N]) -> Self {
        Self::Many(tags.into_iter().map(Into::into).collect())
    }
}

impl<T: Sitemapable> From<&T> for Tags {
    fn from(value: &T) -> Self {
        value.to_sitemap_tag()
    }
}

impl<T: Sitemapable> From<&[T]> for Tags {
    fn from(values: &[T]) -> Self {
        Self::Many(values.iter().map(Sitemapable::to_sitemap_tag).collect())
    }
}

/// A sitemap: a `<urlset>` of [`Url`] tags.
///
/// ```ignore
/// use laravel_sitemap::{Sitemap, Url};
///
/// Sitemap::create()
///     .add(Url::create("/home").set_priority(0.5))
///     .add("/contact")
///     .write_to_file("public/sitemap.xml")?;
/// ```
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sitemap {
    tags: Vec<Url>,
    maximum_tags_per_sitemap: usize,
    stylesheet_url: Option<String>,
}

impl Sitemap {
    /// An empty sitemap.
    pub fn create() -> Self {
        Self::default()
    }

    /// The same as [`Sitemap::create`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Splits the sitemap when it's written and has more than `maximum` tags: the file at the
    /// path becomes a sitemap index of `name_0.xml`, `name_1.xml`, and so on. PHP's default is
    /// 50 000, the limit of the sitemap protocol.
    pub fn max_tags_per_sitemap(&mut self, maximum: usize) -> &mut Self {
        self.maximum_tags_per_sitemap = maximum;
        self
    }

    /// Adds `<?xml-stylesheet type="text/xsl" href="..."?>`.
    pub fn set_stylesheet(&mut self, url: impl Into<String>) -> &mut Self {
        self.stylesheet_url = Some(url.into());
        self
    }

    /// Adds a URL string, a [`Url`], a [`Sitemapable`] value, or several of them. Blank strings
    /// and tags equal to one already added are skipped.
    pub fn add(&mut self, tag: impl Into<Tags>) -> &mut Self {
        match tag.into() {
            Tags::Many(tags) => {
                for tag in tags {
                    self.add(tag);
                }
            }
            Tags::String(url) if url.trim().is_empty() => {}
            Tags::String(url) => self.push(Url::create(url)),
            Tags::Url(url) => self.push(url),
        }

        self
    }

    fn push(&mut self, url: Url) {
        if !self.tags.contains(&url) {
            self.tags.push(url);
        }
    }

    /// The tags, in the order they were added.
    pub fn get_tags(&self) -> &[Url] {
        &self.tags
    }

    /// The first tag with this exact URL.
    pub fn get_url(&self, url: &str) -> Option<&Url> {
        self.tags.iter().find(|tag| tag.url == url)
    }

    /// Whether a tag has this exact URL.
    pub fn has_url(&self, url: &str) -> bool {
        self.get_url(url).is_some()
    }

    /// Sorts the tags like PHP's `sort()` of the tag objects: by URL (byte order, so uppercase
    /// first), then by the last modification date, change frequency, and priority.
    pub fn sort(&mut self) -> &mut Self {
        self.tags.sort_by(|a, b| {
            a.url
                .cmp(&b.url)
                .then_with(|| {
                    a.last_modification_date
                        .as_ref()
                        .map(|date| date.timestamp())
                        .cmp(&b.last_modification_date.as_ref().map(|date| date.timestamp()))
                })
                .then_with(|| a.change_frequency.cmp(&b.change_frequency))
                .then_with(|| a.priority.partial_cmp(&b.priority).unwrap_or(Ordering::Equal))
        });
        self
    }

    /// The tags rendered, the first of each URL: `unique('url')`.
    fn unique_tags(&self) -> Vec<&Url> {
        let mut seen = std::collections::HashSet::new();

        self.tags.iter().filter(|tag| seen.insert(tag.url.as_str())).collect()
    }

    /// The XML of the sitemap, the same as the PHP package's view renders.
    ///
    /// # Panics
    ///
    /// Panics outside an application context, which gives the URL of the application.
    pub fn render(&self) -> String {
        render::sitemap(self.unique_tags(), self.stylesheet_url.as_deref())
    }

    /// Writes the sitemap to `path`, split into an index and numbered sitemaps when it has more
    /// tags than [`max_tags_per_sitemap`](Self::max_tags_per_sitemap).
    ///
    /// # Errors
    ///
    /// Fails when a file can't be written.
    pub fn write_to_file(&self, path: impl AsRef<Path>) -> std::io::Result<&Self> {
        let path = path.as_ref().to_string_lossy().into_owned();

        if !self.should_split() {
            std::fs::write(&path, self.render())?;

            return Ok(self);
        }

        let base_name = Path::new(&path)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();

        for (file, xml) in self.build_split_sitemaps(&path, &base_name) {
            std::fs::write(file, xml)?;
        }

        Ok(self)
    }

    /// Writes the sitemap to `path` on a disk of the application's file storage, split like
    /// [`write_to_file`](Self::write_to_file).
    ///
    /// # Errors
    ///
    /// Fails when the disk isn't configured or the file can't be written.
    pub async fn write_to_disk(&self, disk: &str, path: &str) -> laravel::Result<&Self> {
        let disk = laravel::storage::disk(disk)?;

        if !self.should_split() {
            disk.put(path, self.render()).await?;

            return Ok(self);
        }

        for (file, xml) in self.build_split_sitemaps(path, path) {
            disk.put(&file, xml).await?;
        }

        Ok(self)
    }

    /// The numbered sitemaps and, last, the index at `path`.
    fn build_split_sitemaps(&self, path: &str, url_path: &str) -> Vec<(String, String)> {
        let mut index = SitemapIndex::create();

        if let Some(stylesheet) = &self.stylesheet_url {
            index.set_stylesheet(stylesheet.clone());
        }

        let mut files = Vec::new();
        let tags = self.unique_tags();

        for (key, chunk) in tags.chunks(self.maximum_tags_per_sitemap).enumerate() {
            let mut sitemap = Sitemap::create();

            if let Some(stylesheet) = &self.stylesheet_url {
                sitemap.set_stylesheet(stylesheet.clone());
            }

            for tag in chunk {
                sitemap.add((*tag).clone());
            }

            let suffix = format!("_{key}.xml");
            files.push((path.replace(".xml", &suffix), sitemap.render()));
            index.add(url_path.replace(".xml", &suffix));
        }

        files.push((path.to_owned(), index.render()));
        files
    }

    fn should_split(&self) -> bool {
        self.maximum_tags_per_sitemap > 0 && self.tags.len() > self.maximum_tags_per_sitemap
    }

    /// A `200` response with the XML and `Content-Type: text/xml`.
    pub fn to_response(&self) -> Response {
        xml_response(self.render())
    }
}

impl IntoResponse for Sitemap {
    fn into_response(self) -> Response {
        self.to_response()
    }
}

impl IntoResponse for &Sitemap {
    fn into_response(self) -> Response {
        self.to_response()
    }
}

impl IntoResponse for &mut Sitemap {
    fn into_response(self) -> Response {
        self.to_response()
    }
}

pub(crate) fn xml_response(xml: String) -> Response {
    ([("content-type", "text/xml")], xml).into_response()
}
