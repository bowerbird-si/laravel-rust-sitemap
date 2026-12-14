# Cookbook

Add localized `xhtml:link` alternates, split large URL sets across a `SitemapIndex`, parse W3C Datetime strings for `<lastmod>`, and render sitemaps without Laravel.

## Add localized `hreflang` alternates

Attach `AlternateLink` entries to any `SitemapUrl`. The renderer adds `xmlns:xhtml="http://www.w3.org/1999/xhtml"` automatically only when at least one alternate is present, and checks every `hreflang` against RFC 5646 syntax (including grandfathered tags, duplicate variant/singleton checks, and `"x-default"`).

```rust
use laravel_rust_sitemap::{AlternateLink, Sitemap, SitemapError, SitemapUrl};

fn localized_sitemap() -> Result<String, SitemapError> {
    Sitemap::new()
        .add(
            SitemapUrl::new("https://example.com/en/docs")
                .with_alternate(AlternateLink::new("en", "https://example.com/en/docs"))
                .with_alternate(AlternateLink::new("nl-BE", "https://example.com/nl/docs"))
                .with_alternate(AlternateLink::new("x-default", "https://example.com/en/docs")),
        )
        .render_xml()
}
```

## Shard large sites with `SitemapIndex`

Because Sitemaps 0.9 caps each `<urlset>` at `MAX_ENTRIES` (`50_000`) entries and `MAX_BYTES` (`50 MiB`), split large collections into chunks and list them from a `SitemapIndex`:

```rust
use laravel_rust_sitemap::{LastMod, SitemapError, SitemapIndex, SitemapIndexEntry};

fn build_index(shard_count: usize, updated_at: &str) -> Result<String, SitemapError> {
    let lastmod = LastMod::parse(updated_at)?;
    let mut index = SitemapIndex::new();
    for page in 1..=shard_count {
        index.push(
            SitemapIndexEntry::new(format!("https://example.com/sitemap-{page}.xml"))
                .with_lastmod(lastmod.clone()),
        );
    }
    index.render_xml()
}
```

## Use without Laravel for Rust

Disable default features for static-site generators or CLI jobs that write `sitemap.xml` directly to disk:

```shellscript
cargo add laravel-rust-sitemap --no-default-features
```

Call `sitemap.render_xml()?` or `index.render_xml()?` to obtain the UTF-8 XML string.
