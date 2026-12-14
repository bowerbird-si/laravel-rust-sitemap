//! Build Sitemaps 0.9 XML documents and serve them with Laravel for Rust.
//!
//! ~~~
//! use laravel_rust_sitemap::{Sitemap, SitemapUrl};
//! let sitemap = Sitemap::new().add(SitemapUrl::new("https://example.com/"));
//! assert!(sitemap.render_xml()?.contains("<loc>https://example.com/</loc>"));
//! # Ok::<(), laravel_rust_sitemap::SitemapError>(())
//! ~~~
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod iri;
mod language;
mod lastmod;
#[cfg(feature = "laravel")]
mod response;
mod xml;

pub use lastmod::LastMod;

/// HTTP media type for UTF-8 sitemap XML.
///
/// ~~~
/// assert_eq!(laravel_rust_sitemap::SITEMAP_XML_CONTENT_TYPE, "application/xml; charset=utf-8");
/// ~~~
pub const SITEMAP_XML_CONTENT_TYPE: &str = "application/xml; charset=utf-8";

/// Maximum number of entries per sitemap or sitemap index, inclusive.
///
/// ~~~
/// assert_eq!(laravel_rust_sitemap::MAX_ENTRIES, 50_000);
/// ~~~
pub const MAX_ENTRIES: usize = 50_000;

/// Maximum uncompressed XML size in bytes, inclusive.
///
/// ~~~
/// assert_eq!(laravel_rust_sitemap::MAX_BYTES, 50 * 1024 * 1024);
/// ~~~
pub const MAX_BYTES: usize = 52_428_800;

/// Exclusive URL length bound in Unicode scalar values before XML escaping.
///
/// ~~~
/// assert_eq!(laravel_rust_sitemap::MAX_URL_LENGTH - 1, 2047);
/// ~~~
pub const MAX_URL_LENGTH: usize = 2_048;

/// A validation error while creating a date, rendering XML, or building a response.
///
/// ~~~
/// use laravel_rust_sitemap::{Sitemap, SitemapError, SitemapUrl};
/// let result = Sitemap::new().add(SitemapUrl::new("/relative")).render_xml();
/// assert_eq!(result, Err(SitemapError::InvalidUrl));
/// ~~~
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SitemapError {
    /// A location or alternate target is malformed, shorter than the 12-character `<loc>` minimum, or too long.
    /// ~~~
    /// assert_eq!(laravel_rust_sitemap::SitemapError::InvalidUrl.to_string(), "invalid sitemap URL");
    /// ~~~
    #[error("invalid sitemap URL")]
    InvalidUrl,
    /// A date or timestamp falls outside the supported W3C Datetime formats or range.
    /// ~~~
    /// use laravel_rust_sitemap::{LastMod, SitemapError};
    /// assert_eq!(LastMod::from_ymd(2026, 2, 29), Err(SitemapError::InvalidLastMod));
    /// ~~~
    #[error("invalid sitemap last modification date")]
    InvalidLastMod,
    /// An alternate's language tag is malformed.
    /// ~~~
    /// use laravel_rust_sitemap::{AlternateLink, Sitemap, SitemapError, SitemapUrl};
    /// let page = SitemapUrl::new("https://example.com/")
    ///     .with_alternate(AlternateLink::new("en_US", "https://example.com/en"));
    /// assert_eq!(Sitemap::new().add(page).render_xml(), Err(SitemapError::InvalidHreflang));
    /// ~~~
    #[error("invalid alternate hreflang")]
    InvalidHreflang,
    /// A priority is non-finite or outside the inclusive range 0.0 through 1.0.
    /// ~~~
    /// use laravel_rust_sitemap::{Sitemap, SitemapError, SitemapUrl};
    /// let page = SitemapUrl::new("https://example.com/").with_priority(2.0);
    /// assert_eq!(Sitemap::new().add(page).render_xml(), Err(SitemapError::InvalidPriority));
    /// ~~~
    #[error("sitemap priority must be finite and between 0.0 and 1.0")]
    InvalidPriority,
    /// The sitemap or index contains no entries, which the Sitemaps 0.9 XML schemas reject.
    /// ~~~
    /// use laravel_rust_sitemap::{Sitemap, SitemapError};
    /// assert_eq!(Sitemap::new().render_xml(), Err(SitemapError::EmptyDocument));
    /// ~~~
    #[error("sitemap must contain at least one entry")]
    EmptyDocument,
    /// The sitemap or index exceeds [MAX_ENTRIES].
    /// ~~~
    /// use laravel_rust_sitemap::{MAX_ENTRIES, Sitemap, SitemapError, SitemapUrl};
    /// let mut sitemap = Sitemap::new();
    /// for _ in 0..=MAX_ENTRIES {
    ///     sitemap.push(SitemapUrl::new("https://example.com/"));
    /// }
    /// assert_eq!(sitemap.render_xml(), Err(SitemapError::TooManyEntries));
    /// ~~~
    #[error("sitemap exceeds the entry limit")]
    TooManyEntries,
    /// The serialized document exceeds [MAX_BYTES].
    /// ~~~
    /// assert_eq!(laravel_rust_sitemap::SitemapError::TooLarge.to_string(), "sitemap XML exceeds the byte limit");
    /// ~~~
    #[error("sitemap XML exceeds the byte limit")]
    TooLarge,
    /// A custom Cache-Control value is blank or invalid as an HTTP header value.
    /// ~~~
    /// use laravel_rust_sitemap::SitemapError;
    /// # #[cfg(feature = "laravel")]
    /// assert!(matches!(laravel_rust_sitemap::Sitemap::new().to_response_with_cache_control(" "),
    ///     Err(SitemapError::InvalidCacheControl)));
    /// # #[cfg(not(feature = "laravel"))]
    /// assert_eq!(SitemapError::InvalidCacheControl.to_string(), "invalid Cache-Control header value");
    /// ~~~
    #[error("invalid Cache-Control header value")]
    InvalidCacheControl,
}

/// The expected update frequency of a page.
///
/// ~~~
/// use laravel_rust_sitemap::ChangeFreq;
/// assert_eq!(ChangeFreq::Weekly.as_str(), "weekly");
/// ~~~
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChangeFreq {
    /// Changes on every access.
    /// ~~~
    /// assert_eq!(laravel_rust_sitemap::ChangeFreq::Always.as_str(), "always");
    /// ~~~
    Always,
    /// Changes approximately once an hour.
    /// ~~~
    /// assert_eq!(laravel_rust_sitemap::ChangeFreq::Hourly.as_str(), "hourly");
    /// ~~~
    Hourly,
    /// Changes approximately once a day.
    /// ~~~
    /// assert_eq!(laravel_rust_sitemap::ChangeFreq::Daily.as_str(), "daily");
    /// ~~~
    Daily,
    /// Changes approximately once a week.
    /// ~~~
    /// assert_eq!(laravel_rust_sitemap::ChangeFreq::Weekly.as_str(), "weekly");
    /// ~~~
    Weekly,
    /// Changes approximately once a month.
    /// ~~~
    /// assert_eq!(laravel_rust_sitemap::ChangeFreq::Monthly.as_str(), "monthly");
    /// ~~~
    Monthly,
    /// Changes approximately once a year.
    /// ~~~
    /// assert_eq!(laravel_rust_sitemap::ChangeFreq::Yearly.as_str(), "yearly");
    /// ~~~
    Yearly,
    /// Is archived and is expected to stay fixed.
    /// ~~~
    /// assert_eq!(laravel_rust_sitemap::ChangeFreq::Never.as_str(), "never");
    /// ~~~
    Never,
}

impl ChangeFreq {
    /// Return the lowercase Sitemaps 0.9 keyword.
    ///
    /// ~~~
    /// assert_eq!(laravel_rust_sitemap::ChangeFreq::Daily.as_str(), "daily");
    /// ~~~
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::Hourly => "hourly",
            Self::Daily => "daily",
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
            Self::Yearly => "yearly",
            Self::Never => "never",
        }
    }
}

/// A localized or fallback page attached to a sitemap URL.
///
/// ~~~
/// use laravel_rust_sitemap::{AlternateLink, SitemapUrl};
/// let page = SitemapUrl::new("https://example.com/")
///     .with_alternate(AlternateLink::new("en-US", "https://example.com/en-us"));
/// ~~~
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlternateLink {
    hreflang: String,
    href: String,
}

impl AlternateLink {
    /// Set the language and location. Rendering validates the RFC 5646 syntax,
    /// including grandfathered tags and x-default, and the target URL.
    ///
    /// ~~~
    /// let fallback = laravel_rust_sitemap::AlternateLink::new("x-default", "https://example.com/");
    /// ~~~
    pub fn new(hreflang: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            hreflang: hreflang.into(),
            href: href.into(),
        }
    }
}

/// One page in a sitemap.
///
/// ~~~
/// use laravel_rust_sitemap::{ChangeFreq, SitemapUrl};
/// let page = SitemapUrl::new("https://example.com/posts").with_changefreq(ChangeFreq::Weekly);
/// ~~~
#[derive(Debug, Clone, PartialEq)]
pub struct SitemapUrl {
    loc: String,
    lastmod: Option<LastMod>,
    changefreq: Option<ChangeFreq>,
    priority: Option<f32>,
    alternates: Vec<AlternateLink>,
}

impl SitemapUrl {
    /// Set the page URL and leave all optional elements unset. Rendering validates the URL.
    ///
    /// ~~~
    /// let page = laravel_rust_sitemap::SitemapUrl::new("https://example.com/");
    /// ~~~
    pub fn new(loc: impl Into<String>) -> Self {
        Self {
            loc: loc.into(),
            lastmod: None,
            changefreq: None,
            priority: None,
            alternates: Vec::new(),
        }
    }

    /// Set or replace the last modification date.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{LastMod, SitemapUrl};
    /// let page = SitemapUrl::new("https://example.com/").with_lastmod(LastMod::parse("2026-12-14")?);
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    #[must_use]
    pub fn with_lastmod(mut self, lastmod: LastMod) -> Self {
        self.lastmod = Some(lastmod);
        self
    }

    /// Set or replace the update frequency.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{ChangeFreq, SitemapUrl};
    /// let page = SitemapUrl::new("https://example.com/").with_changefreq(ChangeFreq::Daily);
    /// ~~~
    #[must_use]
    pub fn with_changefreq(mut self, changefreq: ChangeFreq) -> Self {
        self.changefreq = Some(changefreq);
        self
    }

    /// Set or replace the priority. Rendering validates the range and rounds to one decimal place.
    ///
    /// ~~~
    /// let page = laravel_rust_sitemap::SitemapUrl::new("https://example.com/").with_priority(0.5);
    /// ~~~
    #[must_use]
    pub fn with_priority(mut self, priority: f32) -> Self {
        self.priority = Some(priority);
        self
    }

    /// Append an alternate link in insertion order.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{AlternateLink, SitemapUrl};
    /// let page = SitemapUrl::new("https://example.com/")
    ///     .with_alternate(AlternateLink::new("fr", "https://example.com/fr"));
    /// ~~~
    #[must_use]
    pub fn with_alternate(mut self, alternate: AlternateLink) -> Self {
        self.alternates.push(alternate);
        self
    }
}

/// One sitemap location in a sitemap index.
///
/// ~~~
/// let entry = laravel_rust_sitemap::SitemapIndexEntry::new("https://example.com/sitemap-posts.xml");
/// ~~~
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SitemapIndexEntry {
    loc: String,
    lastmod: Option<LastMod>,
}

impl SitemapIndexEntry {
    /// Set the sitemap URL and leave the last modification date unset. Rendering validates the URL.
    ///
    /// ~~~
    /// let entry = laravel_rust_sitemap::SitemapIndexEntry::new("https://example.com/sitemap-posts.xml");
    /// ~~~
    pub fn new(loc: impl Into<String>) -> Self {
        Self {
            loc: loc.into(),
            lastmod: None,
        }
    }

    /// Set or replace the modification date of the linked sitemap.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{LastMod, SitemapIndexEntry};
    /// let entry = SitemapIndexEntry::new("https://example.com/sitemap-posts.xml")
    ///     .with_lastmod(LastMod::parse("2026-12-14")?);
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    #[must_use]
    pub fn with_lastmod(mut self, lastmod: LastMod) -> Self {
        self.lastmod = Some(lastmod);
        self
    }
}

/// An ordered collection of pages.
///
/// ~~~
/// use laravel_rust_sitemap::{Sitemap, SitemapUrl};
/// let document = Sitemap::new().add(SitemapUrl::new("https://example.com/"));
/// assert_eq!(document.len(), 1);
/// ~~~
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Sitemap {
    urls: Vec<SitemapUrl>,
}

impl Sitemap {
    /// Create an empty document.
    ///
    /// ~~~
    /// assert!(laravel_rust_sitemap::Sitemap::new().is_empty());
    /// ~~~
    pub const fn new() -> Self {
        Self { urls: Vec::new() }
    }

    /// Append an entry and return the document.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{Sitemap, SitemapUrl};
    /// let document = Sitemap::new().add(SitemapUrl::new("https://example.com/"));
    /// ~~~
    #[must_use]
    #[allow(clippy::should_implement_trait)]
    pub fn add(mut self, entry: SitemapUrl) -> Self {
        self.push(entry);
        self
    }

    /// Append an entry in place.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{Sitemap, SitemapUrl};
    /// let mut document = Sitemap::new();
    /// document.push(SitemapUrl::new("https://example.com/"));
    /// ~~~
    pub fn push(&mut self, entry: SitemapUrl) -> &mut Self {
        self.urls.push(entry);
        self
    }

    /// Borrow the pages in insertion order.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{Sitemap, SitemapUrl};
    /// let entry = SitemapUrl::new("https://example.com/");
    /// let document = Sitemap::new().add(entry.clone());
    /// assert_eq!(document.urls(), &[entry]);
    /// ~~~
    pub fn urls(&self) -> &[SitemapUrl] {
        &self.urls
    }

    /// Return whether the document is empty.
    ///
    /// ~~~
    /// assert!(laravel_rust_sitemap::Sitemap::new().is_empty());
    /// ~~~
    pub fn is_empty(&self) -> bool {
        self.urls.is_empty()
    }

    /// Return the number of pages, including duplicates.
    ///
    /// ~~~
    /// assert_eq!(laravel_rust_sitemap::Sitemap::new().len(), 0);
    /// ~~~
    pub fn len(&self) -> usize {
        self.urls.len()
    }

    /// Validate the entries and limits, then return UTF-8 XML.
    ///
    /// An empty document renders as an empty urlset element. The caller supplies
    /// locations appropriate for the host of the document.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{Sitemap, SitemapUrl};
    /// let document = Sitemap::new().add(SitemapUrl::new("https://example.com/"));
    /// assert!(document.render_xml()?.contains("<loc>https://example.com/</loc>"));
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    pub fn render_xml(&self) -> Result<String, SitemapError> {
        xml::sitemap(self.urls())
    }
}

/// An ordered collection of sitemap entries.
///
/// ~~~
/// use laravel_rust_sitemap::{SitemapIndex, SitemapIndexEntry};
/// let document = SitemapIndex::new().add(SitemapIndexEntry::new("https://example.com/sitemap-posts.xml"));
/// assert_eq!(document.len(), 1);
/// ~~~
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SitemapIndex {
    entries: Vec<SitemapIndexEntry>,
}

impl SitemapIndex {
    /// Create an empty document.
    ///
    /// ~~~
    /// assert!(laravel_rust_sitemap::SitemapIndex::new().is_empty());
    /// ~~~
    pub const fn new() -> Self {
        Self { entries: Vec::new() }
    }

    /// Append an entry and return the document.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{SitemapIndex, SitemapIndexEntry};
    /// let document = SitemapIndex::new().add(SitemapIndexEntry::new("https://example.com/sitemap-posts.xml"));
    /// ~~~
    #[must_use]
    #[allow(clippy::should_implement_trait)]
    pub fn add(mut self, entry: SitemapIndexEntry) -> Self {
        self.push(entry);
        self
    }

    /// Append an entry in place.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{SitemapIndex, SitemapIndexEntry};
    /// let mut document = SitemapIndex::new();
    /// document.push(SitemapIndexEntry::new("https://example.com/sitemap-posts.xml"));
    /// ~~~
    pub fn push(&mut self, entry: SitemapIndexEntry) -> &mut Self {
        self.entries.push(entry);
        self
    }

    /// Borrow the sitemap entries in insertion order.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{SitemapIndex, SitemapIndexEntry};
    /// let entry = SitemapIndexEntry::new("https://example.com/sitemap-posts.xml");
    /// let document = SitemapIndex::new().add(entry.clone());
    /// assert_eq!(document.entries(), &[entry]);
    /// ~~~
    pub fn entries(&self) -> &[SitemapIndexEntry] {
        &self.entries
    }

    /// Return whether the document is empty.
    ///
    /// ~~~
    /// assert!(laravel_rust_sitemap::SitemapIndex::new().is_empty());
    /// ~~~
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Return the number of sitemap entries, including duplicates.
    ///
    /// ~~~
    /// assert_eq!(laravel_rust_sitemap::SitemapIndex::new().len(), 0);
    /// ~~~
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Validate the entries and limits, then return UTF-8 XML.
    ///
    /// An empty document renders as an empty sitemapindex element. The caller supplies
    /// locations appropriate for the host of the document.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{SitemapIndex, SitemapIndexEntry};
    /// let document = SitemapIndex::new().add(SitemapIndexEntry::new("https://example.com/sitemap-posts.xml"));
    /// assert!(document.render_xml()?.contains("<loc>https://example.com/sitemap-posts.xml</loc>"));
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    pub fn render_xml(&self) -> Result<String, SitemapError> {
        xml::index(self.entries())
    }
}

/// The version of this crate.
///
/// ~~~
/// assert!(!laravel_rust_sitemap::version().is_empty());
/// ~~~
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
