//! The tags of a sitemap: `Spatie\Sitemap\Tags` in the PHP package.

use laravel::time::{Timestamp, ZonedDateTime};

/// A date a tag accepts: a `ZonedDateTime`, which keeps its timezone in the XML, or a `Timestamp`,
/// which is written in UTC. PHP accepts any `DateTimeInterface`.
pub trait IntoDateTime {
    /// The date with its timezone.
    fn into_date_time(self) -> ZonedDateTime;
}

impl IntoDateTime for ZonedDateTime {
    fn into_date_time(self) -> ZonedDateTime {
        self
    }
}

impl IntoDateTime for &ZonedDateTime {
    fn into_date_time(self) -> ZonedDateTime {
        self.clone()
    }
}

impl IntoDateTime for Timestamp {
    fn into_date_time(self) -> ZonedDateTime {
        self.to_zoned_datetime(laravel::time::tz::TimeZone::UTC)
    }
}

/// The path of a URL, as `parse_url($url, PHP_URL_PATH)` reads it.
fn path_of(url: &str) -> &str {
    let rest = if let Some(index) = url.find("://") {
        let after = &url[index + 3..];
        after.find('/').map_or("", |slash| &after[slash..])
    } else if let Some(after) = url.strip_prefix("//") {
        after.find('/').map_or("", |slash| &after[slash..])
    } else {
        url
    };

    rest.split(['?', '#']).next().unwrap_or("")
}

/// A `<url>` of a sitemap: `Spatie\Sitemap\Tags\Url`.
///
/// ```ignore
/// Url::create("/home")
///     .set_last_modification_date(laravel::now().minus(1.day()))
///     .set_change_frequency(Url::CHANGE_FREQUENCY_YEARLY)
///     .set_priority(0.1)
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Url {
    /// The location. A path becomes an absolute URL of the application when the sitemap renders.
    pub url: String,
    /// `<lastmod>`.
    pub last_modification_date: Option<ZonedDateTime>,
    /// `<changefreq>`.
    pub change_frequency: Option<String>,
    /// `<priority>`, between `0.0` and `1.0`.
    pub priority: Option<f64>,
    /// The `<xhtml:link rel="alternate">` links.
    pub alternates: Vec<Alternate>,
    /// The `<image:image>` tags.
    pub images: Vec<Image>,
    /// The `<video:video>` tags.
    pub videos: Vec<Video>,
    /// The `<news:news>` tags.
    pub news: Vec<News>,
}

impl Url {
    pub const CHANGE_FREQUENCY_ALWAYS: &'static str = "always";
    pub const CHANGE_FREQUENCY_HOURLY: &'static str = "hourly";
    pub const CHANGE_FREQUENCY_DAILY: &'static str = "daily";
    pub const CHANGE_FREQUENCY_WEEKLY: &'static str = "weekly";
    pub const CHANGE_FREQUENCY_MONTHLY: &'static str = "monthly";
    pub const CHANGE_FREQUENCY_YEARLY: &'static str = "yearly";
    pub const CHANGE_FREQUENCY_NEVER: &'static str = "never";

    /// A tag for `url`, without other properties.
    pub fn create(url: impl Into<String>) -> Self {
        Self::new(url)
    }

    /// The same as [`Url::create`].
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            last_modification_date: None,
            change_frequency: None,
            priority: None,
            alternates: Vec::new(),
            images: Vec::new(),
            videos: Vec::new(),
            news: Vec::new(),
        }
    }

    /// The type of the tag, `"url"`.
    pub fn get_type(&self) -> &'static str {
        "url"
    }

    #[must_use]
    pub fn set_url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    #[must_use]
    pub fn set_last_modification_date(mut self, date: impl IntoDateTime) -> Self {
        self.last_modification_date = Some(date.into_date_time());
        self
    }

    #[must_use]
    pub fn set_change_frequency(mut self, change_frequency: impl Into<String>) -> Self {
        self.change_frequency = Some(change_frequency.into());
        self
    }

    /// Sets the priority, clamped between `0.0` and `1.0`.
    #[must_use]
    pub fn set_priority(mut self, priority: f64) -> Self {
        self.priority = Some(priority.clamp(0.0, 1.0));
        self
    }

    /// Adds an alternate of the page in another language: `hreflang`.
    #[must_use]
    pub fn add_alternate(mut self, url: impl Into<String>, locale: impl Into<String>) -> Self {
        self.alternates.push(Alternate::new(url, locale));
        self
    }

    /// Adds an image: `addImage` in PHP. Pass a URL, or an [`Image`] with its caption, geo
    /// location, title, and license.
    #[must_use]
    pub fn add_image(mut self, image: impl Into<Image>) -> Self {
        self.images.push(image.into());
        self
    }

    /// Adds a video: `addVideo` in PHP. Build it with [`Video::new`], which fails without a content
    /// location and a player location.
    #[must_use]
    pub fn add_video(mut self, video: Video) -> Self {
        self.videos.push(video);
        self
    }

    /// Adds a Google News tag: `addNews` in PHP.
    #[must_use]
    pub fn add_news(mut self, news: News) -> Self {
        self.news.push(news);
        self
    }

    /// The path of the URL: `/part1/part2` for `http://example.com/part1/part2`.
    pub fn path(&self) -> &str {
        path_of(&self.url)
    }

    /// The non-empty segments of the path.
    pub fn segments(&self) -> Vec<&str> {
        self.path().split('/').filter(|segment| !segment.is_empty()).collect()
    }

    /// The segment at `index`, counting from 1.
    pub fn segment(&self, index: usize) -> Option<&str> {
        index
            .checked_sub(1)
            .and_then(|index| self.segments().get(index).copied())
    }
}

/// A name and a value of an option, such as `("live", "no")` for a video.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair(pub String, pub String);

impl<K: Into<String>, V: Into<String>> From<(K, V)> for Pair {
    fn from((name, value): (K, V)) -> Self {
        Self(name.into(), value.into())
    }
}

fn pairs(items: impl IntoIterator<Item: Into<Pair>>) -> Vec<(String, String)> {
    items
        .into_iter()
        .map(|item| {
            let Pair(name, value) = item.into();
            (name, value)
        })
        .collect()
}

/// An `<xhtml:link rel="alternate">` of a URL: `Spatie\Sitemap\Tags\Alternate`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alternate {
    pub locale: String,
    pub url: String,
}

impl Alternate {
    pub fn create(url: impl Into<String>, locale: impl Into<String>) -> Self {
        Self::new(url, locale)
    }

    pub fn new(url: impl Into<String>, locale: impl Into<String>) -> Self {
        Self {
            locale: locale.into(),
            url: url.into(),
        }
    }

    #[must_use]
    pub fn set_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = locale.into();
        self
    }

    #[must_use]
    pub fn set_url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }
}

/// An `<image:image>` of a URL: `Spatie\Sitemap\Tags\Image`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub url: String,
    pub caption: String,
    pub geo_location: String,
    pub title: String,
    pub license: String,
}

impl Image {
    /// An image at `url`, without a caption, geo location, title, or license.
    pub fn create(url: impl Into<String>) -> Self {
        Self::new(url)
    }

    /// The same as [`Image::create`].
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            caption: String::new(),
            geo_location: String::new(),
            title: String::new(),
            license: String::new(),
        }
    }

    #[must_use]
    pub fn set_url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    #[must_use]
    pub fn set_caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = caption.into();
        self
    }

    #[must_use]
    pub fn set_geo_location(mut self, geo_location: impl Into<String>) -> Self {
        self.geo_location = geo_location.into();
        self
    }

    #[must_use]
    pub fn set_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    #[must_use]
    pub fn set_license(mut self, license: impl Into<String>) -> Self {
        self.license = license.into();
        self
    }
}

impl From<&str> for Image {
    fn from(url: &str) -> Self {
        Self::new(url)
    }
}

impl From<String> for Image {
    fn from(url: String) -> Self {
        Self::new(url)
    }
}

/// A video needs a content location or a player location: PHP's `InvalidArgumentException`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("It's required to provide either a Content Location or Player Location")]
pub struct InvalidVideo;

/// A `<video:video>` of a URL: `Spatie\Sitemap\Tags\Video`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Video {
    pub thumbnail_loc: String,
    pub title: String,
    pub description: String,
    pub content_loc: Option<String>,
    pub player_loc: Option<String>,
    /// Tags such as `<video:live>no</video:live>`, in order.
    pub options: Vec<(String, String)>,
    /// Tags with `relationship="allow"`, in order.
    pub allow: Vec<(String, String)>,
    /// Tags with `relationship="deny"`, in order.
    pub deny: Vec<(String, String)>,
    /// `<video:tag>`s, at most 32.
    pub tags: Vec<String>,
}

impl Video {
    pub const OPTION_PLATFORM_WEB: &'static str = "web";
    pub const OPTION_PLATFORM_MOBILE: &'static str = "mobile";
    pub const OPTION_PLATFORM_TV: &'static str = "tv";
    pub const OPTION_NO: &'static str = "no";
    pub const OPTION_YES: &'static str = "yes";

    /// A video, without options, relationships, or tags. Fails, like the PHP constructor, without
    /// a content location and a player location.
    pub fn new(
        thumbnail_loc: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
        content_loc: Option<&str>,
        player_loc: Option<&str>,
    ) -> Result<Self, InvalidVideo> {
        if content_loc.is_none() && player_loc.is_none() {
            return Err(InvalidVideo);
        }

        Ok(Self {
            thumbnail_loc: thumbnail_loc.into(),
            title: title.into(),
            description: description.into(),
            content_loc: content_loc.map(str::to_owned),
            player_loc: player_loc.map(str::to_owned),
            options: Vec::new(),
            allow: Vec::new(),
            deny: Vec::new(),
            tags: Vec::new(),
        })
    }

    #[must_use]
    pub fn set_thumbnail_loc(mut self, thumbnail_loc: impl Into<String>) -> Self {
        self.thumbnail_loc = thumbnail_loc.into();
        self
    }

    #[must_use]
    pub fn set_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    #[must_use]
    pub fn set_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    #[must_use]
    pub fn set_content_loc(mut self, content_loc: Option<&str>) -> Self {
        self.content_loc = content_loc.map(str::to_owned);
        self
    }

    #[must_use]
    pub fn set_player_loc(mut self, player_loc: Option<&str>) -> Self {
        self.player_loc = player_loc.map(str::to_owned);
        self
    }

    #[must_use]
    pub fn set_options(mut self, options: impl IntoIterator<Item: Into<Pair>>) -> Self {
        self.options = pairs(options);
        self
    }

    #[must_use]
    pub fn set_allow(mut self, allow: impl IntoIterator<Item: Into<Pair>>) -> Self {
        self.allow = pairs(allow);
        self
    }

    #[must_use]
    pub fn set_deny(mut self, deny: impl IntoIterator<Item: Into<Pair>>) -> Self {
        self.deny = pairs(deny);
        self
    }

    /// Sets the tags, keeping the first 32: the maximum allowed.
    #[must_use]
    pub fn set_tags(mut self, tags: impl IntoIterator<Item: Into<String>>) -> Self {
        self.tags = tags.into_iter().take(32).map(Into::into).collect();
        self
    }
}

/// A `<news:news>` of a URL: `Spatie\Sitemap\Tags\News`.
#[derive(Debug, Clone, PartialEq)]
pub struct News {
    pub name: String,
    pub language: String,
    pub title: String,
    pub publication_date: ZonedDateTime,
    /// Tags such as `<news:access>Subscription</news:access>`, in order.
    pub options: Vec<(String, String)>,
}

impl News {
    pub const OPTION_ACCESS_SUB: &'static str = "Subscription";
    pub const OPTION_ACCESS_REG: &'static str = "Registration";
    pub const OPTION_GENRES_PR: &'static str = "PressRelease";
    pub const OPTION_GENRES_SATIRE: &'static str = "Satire";
    pub const OPTION_GENRES_BLOG: &'static str = "Blog";
    pub const OPTION_GENRES_OPED: &'static str = "OpEd";
    pub const OPTION_GENRES_OPINION: &'static str = "Opinion";
    pub const OPTION_GENRES_UG: &'static str = "UserGenerated";

    /// A news tag, without options.
    pub fn new(
        name: impl Into<String>,
        language: impl Into<String>,
        title: impl Into<String>,
        publication_date: impl IntoDateTime,
    ) -> Self {
        Self {
            name: name.into(),
            language: language.into(),
            title: title.into(),
            publication_date: publication_date.into_date_time(),
            options: Vec::new(),
        }
    }

    #[must_use]
    pub fn set_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    #[must_use]
    pub fn set_language(mut self, language: impl Into<String>) -> Self {
        self.language = language.into();
        self
    }

    #[must_use]
    pub fn set_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    #[must_use]
    pub fn set_publication_date(mut self, publication_date: impl IntoDateTime) -> Self {
        self.publication_date = publication_date.into_date_time();
        self
    }

    #[must_use]
    pub fn set_options(mut self, options: impl IntoIterator<Item: Into<Pair>>) -> Self {
        self.options = pairs(options);
        self
    }
}

/// A `<sitemap>` of a sitemap index: `Spatie\Sitemap\Tags\Sitemap`.
#[derive(Debug, Clone, PartialEq)]
pub struct Sitemap {
    pub url: String,
    /// `<lastmod>`, the current time unless set.
    pub last_modification_date: ZonedDateTime,
}

impl Sitemap {
    /// A sitemap entry for `url`, last modified now.
    ///
    /// # Panics
    ///
    /// Panics outside an application context, which gives the current time.
    pub fn create(url: impl Into<String>) -> Self {
        Self::new(url)
    }

    /// The same as [`Sitemap::create`].
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            last_modification_date: laravel::now(),
        }
    }

    /// The type of the tag, `"sitemap"`.
    pub fn get_type(&self) -> &'static str {
        "sitemap"
    }

    #[must_use]
    pub fn set_url(mut self, url: impl Into<String>) -> Self {
        self.url = url.into();
        self
    }

    #[must_use]
    pub fn set_last_modification_date(mut self, date: impl IntoDateTime) -> Self {
        self.last_modification_date = date.into_date_time();
        self
    }

    /// The path of the URL.
    pub fn path(&self) -> &str {
        path_of(&self.url)
    }
}

impl From<&str> for Sitemap {
    fn from(url: &str) -> Self {
        Self::create(url)
    }
}

impl From<String> for Sitemap {
    fn from(url: String) -> Self {
        Self::create(url)
    }
}

impl From<&String> for Sitemap {
    fn from(url: &String) -> Self {
        Self::create(url.as_str())
    }
}
