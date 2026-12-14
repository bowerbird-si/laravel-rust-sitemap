# XML Sitemaps (Sitemaps 0.9)

This original package builds and validates Sitemaps 0.9 `<urlset>` and `<sitemapindex>` XML documents and serves HTTP responses in Laravel for Rust 0.3.

## Model and validation contract

- `Sitemap` builds a `<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">` document from `SitemapUrl` entries (`loc`, optional `LastMod`, `ChangeFreq`, `priority`, and `AlternateLink` hreflang alternates).
- `SitemapIndex` builds a `<sitemapindex xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">` document from `SitemapIndexEntry` items (`loc`, optional `LastMod`).
- `xmlns:xhtml="http://www.w3.org/1999/xhtml"` is added to `<urlset>` only when at least one URL includes an `AlternateLink`.
- `LastMod` validates Sitemaps 0.9 XSD-compatible W3C Datetime values (`YYYY-MM-DD` with optional `Z`/`±hh:mm` and `YYYY-MM-DDThh:mm:ss[.fraction](Z|±hh:mm)` with `|offset| <= 14:00`) across Gregorian years `0001..=9999`.
- Rendering (`render_xml`) enforces Sitemaps 0.9 schema and protocol constraints:
  - At least 1 entry (`SitemapError::EmptyDocument` on empty builders) and at most `MAX_ENTRIES` (`50_000`, inclusive) entries per document.
  - At most `MAX_BYTES` (`52_428_800`, inclusive) uncompressed UTF-8 XML bytes.
  - Strictly fewer than `MAX_URL_LENGTH` (`2_048`, exclusive — at most 2,047 Unicode scalar values before XML escaping) for every `http://` or `https://` URL. Callers enforce same-host and serving-directory scope for `<loc>` entries.
  - Finite `priority` within `0.0..=1.0`, rendered with one decimal place.
  - RFC 5646 syntax validation (including grandfathered tags, duplicate variant/singleton checks, and `"x-default"`) for `AlternateLink` `hreflang`.
  - XML entity escaping and illegal XML 1.0 character handling.

## Laravel integration

Enabled by default behind the `laravel` Cargo feature (disable default features for framework-free use):

- `Sitemap::to_response`, `Sitemap::to_response_with_cache_control`, `SitemapIndex::to_response`, and `SitemapIndex::to_response_with_cache_control` return `Result<laravel::http::Response, SitemapError>` with `200 OK`, `Content-Type: application/xml; charset=utf-8`, `X-Content-Type-Options: nosniff`, and `Cache-Control: public, max-age=300` by default.

## Scope

The package generates Sitemaps 0.9 XML documents and HTTP responses in memory. Crawling routes, sharding large sites across multiple sitemaps, gzip compression, and `robots.txt` registration belong in the application layer.
