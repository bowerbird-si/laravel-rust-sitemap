# Troubleshooting

Diagnose Sitemaps 0.9 validation and protocol limit errors when building `<urlset>` and `<sitemapindex>` documents.

| Error | Cause | Fix |
| --- | --- | --- |
| `SitemapError::InvalidUrl` | A `<loc>` or alternate `href` was not an absolute `http://` or `https://` URL, contained disallowed characters or invalid `%XX` escapes, or had 2,048 or more Unicode scalar values. | Supply valid absolute `http://` or `https://` URLs shorter than `MAX_URL_LENGTH` (`2_048`) characters. |
| `SitemapError::InvalidLastMod` | `LastMod::from_ymd`, `from_ymd_hms_utc`, `from_unix_secs`, or `parse` received a year outside `0001..=9999`, an invalid date/time, or a format outside the Sitemaps 0.9 XSD subset (such as year-only, minute-only, or timezone offsets beyond `±14:00`). | Use complete dates (`2026-12-14`) or second-precision timestamps with timezone (`2026-12-14T12:00:00Z`). |
| `SitemapError::InvalidHreflang` | An `AlternateLink` `hreflang` failed RFC 5646 syntax validation (including grandfathered tags and `"x-default"`, for example `en_US` or `en-u`). | Use hyphen-separated RFC 5646 language tags such as `en`, `nl-BE`, or `"x-default"`. |
| `SitemapError::InvalidPriority` | `with_priority` received a non-finite value (`NaN`/`±Inf`) or a value outside `0.0..=1.0`. | Pass a finite `f32` between `0.0` and `1.0` inclusive. |
| `SitemapError::EmptyDocument` | `render_xml` or `to_response` was called on a `Sitemap` or `SitemapIndex` with zero entries, which the Sitemaps 0.9 XML schemas reject. | Add at least one `SitemapUrl` or `SitemapIndexEntry` before rendering. |
| `SitemapError::TooManyEntries` | A `Sitemap` or `SitemapIndex` contained more than `MAX_ENTRIES` (`50_000`) entries. | Split entries across multiple sitemaps and reference them from a `SitemapIndex`. |
| `SitemapError::TooLarge` | The rendered XML document exceeded `MAX_BYTES` (`52_428_800` uncompressed bytes). | Reduce the number of URLs per sitemap shard so each file is at most 50 MiB. |
| `SitemapError::InvalidCacheControl` | `to_response_with_cache_control` received a blank string or invalid HTTP header value. | Supply a non-blank ASCII directive such as `public, max-age=300`. |
