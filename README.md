# laravel-rust-sitemap

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/laravel-rust-sitemap/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/laravel-rust-sitemap/actions/workflows/ci.yml) [![status: alpha](https://img.shields.io/badge/status-alpha-orange?style=flat)](#status-and-licence) [![crates.io](https://img.shields.io/crates/v/laravel-rust-sitemap?style=flat&logo=rust&label=crates.io)](https://crates.io/crates/laravel-rust-sitemap) [![docs.rs](https://img.shields.io/docsrs/laravel-rust-sitemap?style=flat&logo=docsdotrs&label=docs.rs)](https://docs.rs/laravel-rust-sitemap) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue?style=flat)](LICENSE) [![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen?style=flat&logo=rust)](https://github.com/bowerbird-si/laravel-rust-sitemap/blob/main/crates/laravel-rust-sitemap/src/lib.rs) [![Discord](https://img.shields.io/badge/community-Discord-5865F2?style=flat&logo=discord)](https://bowerbird.si/community)
<!-- /kit:badges -->

XML Sitemap and Sitemap Index (Sitemaps 0.9) builder and HTTP responses for Laravel for Rust. Build Sitemaps 0.9 `<urlset>` and `<sitemapindex>` XML documents with XSD-compatible `<lastmod>`, `hreflang` alternates (`xmlns:xhtml`, which requires the XHTML namespace declaration alongside the base Sitemaps 0.9 XSD), and protocol limit checks. Callers are responsible for ensuring `<loc>` URLs belong to the sitemap's serving host and path scope as required by the Sitemaps 0.9 protocol.

## Quick start

```shellscript
cargo add laravel-rust-sitemap
```

```rust
use laravel_rust_sitemap::{
    AlternateLink, ChangeFreq, LastMod, Sitemap, SitemapError, SitemapIndex, SitemapIndexEntry,
    SitemapUrl,
};

fn main() -> Result<(), SitemapError> {
    let lastmod = LastMod::from_ymd(2026, 12, 14)?;
    let sitemap = Sitemap::new().add(
        SitemapUrl::new("https://example.com/posts")
            .with_lastmod(lastmod.clone())
            .with_changefreq(ChangeFreq::Weekly)
            .with_priority(0.5)
            .with_alternate(AlternateLink::new("fr", "https://example.com/fr/posts")),
    );
    let index = SitemapIndex::new()
        .add(SitemapIndexEntry::new("https://example.com/sitemap-posts.xml").with_lastmod(lastmod));

    print!("{}{}", sitemap.render_xml()?, index.render_xml()?);
    Ok(())
}
```

See the [compiled example](https://github.com/bowerbird-si/laravel-rust-sitemap/blob/main/crates/laravel-rust-sitemap/examples/quickstart.rs).

## Installation and configuration

The default `laravel` feature provides `to_response` and `to_response_with_cache_control` on `Sitemap` and `SitemapIndex`. Install with `--no-default-features` to build and render XML sitemaps without Laravel.

Read [Getting started](https://github.com/bowerbird-si/laravel-rust-sitemap/blob/main/docs/getting-started.md) for Laravel routes, W3C Datetime timestamps, `hreflang` alternates, and protocol limits.

## Compatibility

<!-- kit:compatibility -->
| Crate | Framework | Lowest supported | Latest tested | MSRV |
| --- | --- | --- | --- | --- |
| `laravel-rust-sitemap` | `laravel-rust` 0.5 | 0.5.0 | 0.5.0 | 1.99 |
<!-- /kit:compatibility -->

<!-- kit:counts -->
17 tests (counted by `kit readme`)
<!-- /kit:counts -->

<!-- kit:related -->
## Related packages

- [`laravel-go-sitemap`](https://github.com/bowerbird-si/laravel-go-sitemap): the Go version of this package.
<!-- /kit:related -->

## Contributing

Issues and pull requests are welcome, of any size: bug reports, failing test cases, docs fixes, new
features. Contributions written with AI coding agents are welcome too; please say what you checked. Run
`scripts/kit ci` before opening a pull request, and see [CONTRIBUTING.md](https://github.com/bowerbird-si/laravel-rust-sitemap/blob/main/CONTRIBUTING.md). If you aren't
sure, open an issue first.

## Credits

Implements the [Sitemaps 0.9 XML protocol](https://www.sitemaps.org/protocol.html) and [W3C Datetime](https://www.w3.org/TR/NOTE-datetime) formatting for Laravel for Rust.

## Status and licence

Maintenance status: active. MIT licensed, see [LICENSE](LICENSE).

Community package, not affiliated with Laravel.
