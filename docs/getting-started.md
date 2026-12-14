# Getting started

Install the crate, build a validated Sitemaps 0.9 `<urlset>` or `<sitemapindex>`, and serve XML responses from Laravel for Rust routes.

## Install

Use Rust 1.99 or later with Laravel for Rust 0.3.

```shellscript
cargo add laravel-rust-sitemap
```

The default `laravel` feature adds HTTP response helpers. Disable default features with `--no-default-features` to render XML sitemaps without the framework.

## Build a sitemap and sitemap index

The [quick-start example](../crates/laravel-rust-sitemap/examples/quickstart.rs) creates a `Sitemap` with `LastMod`, `ChangeFreq`, `priority`, and `AlternateLink`, builds a `SitemapIndex`, and prints both XML documents. Both documents require at least one entry to satisfy the Sitemaps 0.9 schemas.

Per the [Sitemaps 0.9 protocol](https://www.sitemaps.org/protocol.html), all `<loc>` URLs in a sitemap must share the host and scheme where the sitemap is served (and stay within the directory path of the sitemap file), and a sitemap index must list sitemaps on the same host. `render_xml` validates URL syntax and length; callers enforce host and path-scope rules for their serving location.

| Sitemaps 0.9 limit | Constant | Rule |
| --- | --- | --- |
| Maximum entries per document | `MAX_ENTRIES` (`50_000`) | Inclusive |
| Maximum uncompressed XML size | `MAX_BYTES` (`52_428_800`) | Inclusive (50 MiB) |
| Maximum URL length | `MAX_URL_LENGTH` (`2_048`) | Exclusive (up to 2,047 Unicode scalar values before escaping) |
| Default Laravel `Cache-Control` | — | `public, max-age=300` |

## Serve sitemaps in Laravel

See the [Laravel route example](../crates/laravel-rust-sitemap/examples/laravel.rs) for mounting `/sitemap.xml` and `/sitemap-posts.xml`. Call `to_response()` or `to_response_with_cache_control(...)` on `Sitemap` or `SitemapIndex` to return `200 OK`, `Content-Type: application/xml; charset=utf-8`, `X-Content-Type-Options: nosniff`, and `Cache-Control`.

Read the [cookbook](cookbook.md) for localized `hreflang` alternates, sharding across multiple sitemaps, and framework-free usage.
