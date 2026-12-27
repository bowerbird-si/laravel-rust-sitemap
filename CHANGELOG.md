# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.4.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.3
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-sitemap = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-sitemap = "0.4"
```

## [0.3.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The requirement line in the getting-started guide names the current framework version.

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-sitemap = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-sitemap = "0.3"
```

## [0.2.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).

### Migration from 0.1

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-sitemap = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-sitemap = "0.2"
```


## [0.1.0] - 2026-12-14

### Added

- Sitemaps 0.9 `<urlset>` and `<sitemapindex>` builders (`Sitemap`, `SitemapUrl`, `SitemapIndex`, `SitemapIndexEntry`, `ChangeFreq`, `LastMod`, `AlternateLink`, `SitemapError`).
- Strict Sitemaps 0.9 schema and protocol validation for non-empty documents, `http(s)` URLs (`< 2_048` Unicode scalar values), XSD-compatible `<lastmod>` (`0001..=9999`), finite `0.0..=1.0` priority, RFC 5646 syntax + `x-default` `hreflang`, `50_000` entry cap, and `50 MiB` uncompressed XML byte cap.
- Laravel for Rust 0.3 XML HTTP response helpers (`to_response`, `to_response_with_cache_control`) behind the default `laravel` feature, plus framework-free mode, conformance tests, compiled examples, and docs.
