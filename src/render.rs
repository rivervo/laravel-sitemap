//! The output of the PHP package's Blade views (`resources/views`), written out byte for byte.

use laravel::time::ZonedDateTime;

use crate::tags::{Image, News, Sitemap as SitemapTag, Url, Video};

const XML_DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";

const URLSET: &str = "<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" \
xmlns:xhtml=\"http://www.w3.org/1999/xhtml\" \
xmlns:image=\"http://www.google.com/schemas/sitemap-image/1.1\" \
xmlns:video=\"http://www.google.com/schemas/sitemap-video/1.1\" \
xmlns:news=\"http://www.google.com/schemas/sitemap-news/0.9\">\n";

/// Blade's `{{ }}`: `htmlspecialchars` with `ENT_QUOTES`.
pub(crate) fn e(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());

    for character in value.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#039;"),
            other => escaped.push(other),
        }
    }

    escaped
}

/// PHP's `empty()` of a string: `""` and `"0"` are empty.
pub(crate) fn is_empty(value: &str) -> bool {
    value.is_empty() || value == "0"
}

/// `DateTime::ATOM` and Carbon's `toW3cString()`: `2016-01-01T00:00:00+00:00`.
pub(crate) fn atom(date: &ZonedDateTime) -> String {
    date.strftime("%Y-%m-%dT%H:%M:%S%:z").to_string()
}

/// PHP's `number_format($value, 1)`, which rounds the decimal value half away from zero, so
/// `0.15` gives `0.2`.
pub(crate) fn number_format_1(value: f64) -> String {
    let negative = value < 0.0;
    // Fifteen decimals, as PHP pre-rounds to the value's decimal representation.
    let decimal = format!("{:.15}", value.abs());
    let (integer, fraction) = decimal.split_once('.').unwrap_or((&decimal, "0"));
    let mut tenths: u64 = integer.parse::<u64>().unwrap_or(0) * 10;
    let mut digits = fraction.bytes();
    tenths += u64::from(digits.next().unwrap_or(b'0') - b'0');

    if digits.next().unwrap_or(b'0') >= b'5' {
        tenths += 1;
    }

    let sign = if negative && tenths != 0 { "-" } else { "" };

    format!("{sign}{}.{}", tenths / 10, tenths % 10)
}

fn url(path: &str) -> String {
    laravel::url::to(path)
}

fn stylesheet(out: &mut String, stylesheet_url: Option<&str>) {
    if let Some(href) = stylesheet_url.filter(|href| !is_empty(href)) {
        out.push_str("<?xml-stylesheet type=\"text/xsl\" href=\"");
        out.push_str(&e(href));
        out.push_str("\"?>\n");
    }
}

/// `sitemap.blade.php`.
pub(crate) fn sitemap<'a>(tags: impl IntoIterator<Item = &'a Url>, stylesheet_url: Option<&str>) -> String {
    let mut out = String::from(XML_DECLARATION);
    stylesheet(&mut out, stylesheet_url);
    out.push_str(URLSET);

    for tag in tags {
        out.push_str("    ");
        url_tag(&mut out, tag);
    }

    out.push_str("</urlset>\n");
    out
}

/// `url.blade.php`.
fn url_tag(out: &mut String, tag: &Url) {
    out.push_str("<url>\n");

    if !is_empty(&tag.url) {
        out.push_str(&format!("    <loc>{}</loc>\n", e(&url(&tag.url))));
    }

    for alternate in &tag.alternates {
        out.push_str(&format!(
            "    <xhtml:link rel=\"alternate\" hreflang=\"{}\" href=\"{}\" />\n",
            e(&alternate.locale),
            e(&url(&alternate.url))
        ));
    }

    if let Some(date) = &tag.last_modification_date {
        out.push_str(&format!("    <lastmod>{}</lastmod>\n", e(&atom(date))));
    }

    if let Some(change_frequency) = &tag.change_frequency {
        out.push_str(&format!("    <changefreq>{}</changefreq>\n", e(change_frequency)));
    }

    if let Some(priority) = tag.priority {
        out.push_str(&format!("    <priority>{}</priority>\n", number_format_1(priority)));
    }

    out.push_str("    ");
    for item in &tag.images {
        image(out, item);
    }

    out.push_str("    ");
    for item in &tag.videos {
        video(out, item);
    }

    out.push_str("    ");
    for item in &tag.news {
        news(out, item);
    }

    out.push_str("</url>\n");
}

/// `image.blade.php`.
fn image(out: &mut String, image: &Image) {
    out.push_str("<image:image>\n");

    if !is_empty(&image.url) {
        out.push_str(&format!("    <image:loc>{}</image:loc>\n", e(&url(&image.url))));
    }

    for (name, value) in [
        ("caption", &image.caption),
        ("geo_location", &image.geo_location),
        ("title", &image.title),
        ("license", &image.license),
    ] {
        if !is_empty(value) {
            out.push_str(&format!("    <image:{name}>{}</image:{name}>\n", e(value)));
        }
    }

    out.push_str("</image:image>\n");
}

/// `video.blade.php`.
fn video(out: &mut String, video: &Video) {
    out.push_str("<video:video>\n");
    out.push_str(&format!(
        "    <video:thumbnail_loc>{}</video:thumbnail_loc>\n",
        e(&video.thumbnail_loc)
    ));
    out.push_str(&format!("    <video:title>{}</video:title>\n", e(&video.title)));
    out.push_str(&format!(
        "    <video:description>{}</video:description>\n",
        e(&video.description)
    ));

    if let Some(content_loc) = video.content_loc.as_deref().filter(|value| !is_empty(value)) {
        out.push_str(&format!(
            "    <video:content_loc>{}</video:content_loc>\n",
            e(content_loc)
        ));
    }

    if let Some(player_loc) = video.player_loc.as_deref().filter(|value| !is_empty(value)) {
        out.push_str(&format!("    <video:player_loc>{}</video:player_loc>\n", e(player_loc)));
    }

    for (tag, value) in &video.options {
        let tag = e(tag);
        out.push_str(&format!("    <video:{tag}>{}</video:{tag}>\n", e(value)));
    }

    for (tag, value) in &video.allow {
        let tag = e(tag);
        out.push_str(&format!(
            "    <video:{tag} relationship=\"allow\">{}</video:{tag}>\n",
            e(value)
        ));
    }

    for (tag, value) in &video.deny {
        let tag = e(tag);
        out.push_str(&format!(
            "    <video:{tag} relationship=\"deny\">{}</video:{tag}>\n",
            e(value)
        ));
    }

    for tag in &video.tags {
        out.push_str(&format!("    <video:tag>{}</video:tag>\n", e(tag)));
    }

    out.push_str("</video:video>\n");
}

/// `news.blade.php`, which has no newline at its end.
fn news(out: &mut String, news: &News) {
    out.push_str("<news:news>\n");
    out.push_str("    <news:publication>\n");
    out.push_str(&format!("        <news:name>{}</news:name>\n", e(&news.name)));
    out.push_str(&format!(
        "        <news:language>{}</news:language>\n",
        e(&news.language)
    ));
    out.push_str("    </news:publication>\n");
    out.push_str(&format!("    <news:title>{}</news:title>\n", e(&news.title)));
    out.push_str(&format!(
        "    <news:publication_date>{}</news:publication_date>\n",
        e(&atom(&news.publication_date))
    ));

    for (tag, value) in &news.options {
        let tag = e(tag);
        out.push_str(&format!("    <news:{tag}>{}</news:{tag}>\n", e(value)));
    }

    out.push_str("</news:news>");
}

/// `sitemapIndex/index.blade.php`.
pub(crate) fn index(tags: &[SitemapTag], stylesheet_url: Option<&str>) -> String {
    let mut out = String::from(XML_DECLARATION);
    stylesheet(&mut out, stylesheet_url);
    out.push_str("<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");

    for tag in tags {
        out.push_str("    ");
        index_sitemap(&mut out, tag);
    }

    out.push_str("</sitemapindex>\n");
    out
}

/// `sitemapIndex/sitemap.blade.php`.
fn index_sitemap(out: &mut String, tag: &SitemapTag) {
    out.push_str("<sitemap>\n    ");

    if !is_empty(&tag.url) {
        out.push_str(&format!("    <loc>{}</loc>\n    ", e(&url(&tag.url))));
    }

    out.push_str(&format!(
        "        <lastmod>{}</lastmod>\n    ",
        e(&atom(&tag.last_modification_date))
    ));
    out.push_str("</sitemap>\n");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_format_rounds_like_php() {
        let cases = [
            (0.15, "0.2"),
            (0.25, "0.3"),
            (0.35, "0.4"),
            (0.05, "0.1"),
            (0.45, "0.5"),
            (0.95, "1.0"),
            (0.123, "0.1"),
            (0.0, "0.0"),
            (1.0, "1.0"),
            (0.65, "0.7"),
        ];

        for (value, expected) in cases {
            assert_eq!(number_format_1(value), expected, "{value}");
        }
    }

    #[test]
    fn escapes_like_htmlspecialchars() {
        assert_eq!(e("it's \"<a>\" & b"), "it&#039;s &quot;&lt;a&gt;&quot; &amp; b");
    }
}
