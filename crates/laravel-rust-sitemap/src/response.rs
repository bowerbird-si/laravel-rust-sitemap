use laravel::http::{HeaderValue, Response, header};

use crate::{SITEMAP_XML_CONTENT_TYPE, Sitemap, SitemapError, SitemapIndex};

const DEFAULT_CACHE_CONTROL: &str = "public, max-age=300";

impl Sitemap {
    /// Render a 200 OK XML response with nosniff and public caching for 300 seconds.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{Sitemap, SitemapUrl};
    /// let sitemap = Sitemap::new().add(SitemapUrl::new("https://example.com/"));
    /// let response = sitemap.to_response()?;
    /// assert_eq!(response.headers()["cache-control"], "public, max-age=300");
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    pub fn to_response(&self) -> Result<Response, SitemapError> {
        self.to_response_with_cache_control(DEFAULT_CACHE_CONTROL)
    }

    /// Render an XML response with a custom nonblank Cache-Control header value.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{Sitemap, SitemapUrl};
    /// let response = Sitemap::new()
    ///     .add(SitemapUrl::new("https://example.com/"))
    ///     .to_response_with_cache_control("no-store")?;
    /// assert_eq!(response.headers()["cache-control"], "no-store");
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    pub fn to_response_with_cache_control(&self, cache_control: &str) -> Result<Response, SitemapError> {
        xml_response(cache_control, || self.render_xml())
    }
}

impl SitemapIndex {
    /// Render a 200 OK XML response with nosniff and public caching for 300 seconds.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{SitemapIndex, SitemapIndexEntry};
    /// let index = SitemapIndex::new().add(SitemapIndexEntry::new("https://example.com/sitemap-posts.xml"));
    /// let response = index.to_response()?;
    /// assert_eq!(response.headers()["cache-control"], "public, max-age=300");
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    pub fn to_response(&self) -> Result<Response, SitemapError> {
        self.to_response_with_cache_control(DEFAULT_CACHE_CONTROL)
    }

    /// Render an XML response with a custom nonblank Cache-Control header value.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::{SitemapIndex, SitemapIndexEntry};
    /// let response = SitemapIndex::new()
    ///     .add(SitemapIndexEntry::new("https://example.com/sitemap-posts.xml"))
    ///     .to_response_with_cache_control("private, max-age=60")?;
    /// assert_eq!(response.headers()["cache-control"], "private, max-age=60");
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    pub fn to_response_with_cache_control(&self, cache_control: &str) -> Result<Response, SitemapError> {
        xml_response(cache_control, || self.render_xml())
    }
}

fn xml_response(
    cache_control: &str,
    render: impl FnOnce() -> Result<String, SitemapError>,
) -> Result<Response, SitemapError> {
    if cache_control.trim().is_empty() {
        return Err(SitemapError::InvalidCacheControl);
    }
    let cache_control =
        HeaderValue::from_str(cache_control).map_err(|_| SitemapError::InvalidCacheControl)?;
    let mut response = Response::new(render()?);
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(SITEMAP_XML_CONTENT_TYPE),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::CACHE_CONTROL, cache_control);
    Ok(response)
}
