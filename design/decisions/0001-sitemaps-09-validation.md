# 0001. Strict Sitemaps 0.9 validation at render time

## Decision

- Validate `LastMod` at construction time (`from_ymd`, `from_ymd_hms_utc`, `from_unix_secs`, `parse`), and keep `SitemapUrl`, `SitemapIndexEntry`, and `AlternateLink` chainable builders infallible while validating URLs, priorities, hreflang tags, entry counts, and byte limits in `render_xml()`.
- Emit `xmlns:xhtml` only when at least one `SitemapUrl` includes an `AlternateLink`.

## Consequences

- Building sitemaps with chained builders stays ergonomic, while protocol violations (over 50,000 entries, over 50 MiB, URLs of 2,048+ characters, out-of-range priorities, or invalid `hreflang` tags) fail deterministically with typed `SitemapError` values before invalid XML reaches search crawlers.
- Sitemaps without localized alternates produce minimal standard Sitemaps 0.9 XML with no unused namespace declarations.
