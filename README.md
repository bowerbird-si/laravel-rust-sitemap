# laravel-rust-sitemap

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/laravel-rust-sitemap/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/laravel-rust-sitemap/actions/workflows/ci.yml) [![status: pre-release](https://img.shields.io/badge/status-pre--release-orange?style=flat)](#status-and-licence) [![docs](https://img.shields.io/badge/docs-guide-blue?style=flat&logo=readthedocs)](https://github.com/bowerbird-si/laravel-rust-sitemap/blob/main/docs/index.md) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![Licence: MIT](https://img.shields.io/badge/licence-MIT-blue?style=flat)](LICENSE) [![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen?style=flat&logo=rust)](https://github.com/bowerbird-si/laravel-rust-sitemap/blob/main/crates/laravel-rust-sitemap/src/lib.rs)
<!-- /kit:badges -->

XML Sitemap and Sitemap Index (Sitemaps 0.9) builder and HTTP responses for Laravel for Rust.

**Status:** in development, not released yet.

## Quick start

```toml
[dependencies]
laravel-rust-sitemap = { git = "https://github.com/bowerbird-si/laravel-rust-sitemap" }
```

```rust
//! Quick start: the README shows this program, and CI builds and runs it.

fn main() {
    println!("laravel-rust-sitemap {}", laravel_rust_sitemap::version());
}
```

The same program is [`crates/laravel-rust-sitemap/examples/quickstart.rs`](https://github.com/bowerbird-si/laravel-rust-sitemap/blob/main/crates/laravel-rust-sitemap/examples/quickstart.rs);
CI builds and runs it.

## Installation and configuration

See the [guide](https://github.com/bowerbird-si/laravel-rust-sitemap/blob/main/docs/index.md).

## Compatibility

<!-- kit:compatibility -->
| Crate | Framework | Lowest supported | Latest tested | MSRV |
| --- | --- | --- | --- | --- |
| `laravel-rust-sitemap` | none | — | — | 1.99 |
<!-- /kit:compatibility -->

<!-- kit:counts -->
1 tests (counted by `kit readme`)
<!-- /kit:counts -->

<!-- kit:related -->
<!-- /kit:related -->

## Contributing

Issues and pull requests are welcome, of any size: bug reports, failing test cases, docs fixes, new
features. Contributions written with AI coding agents are welcome too; please say what you checked. Run
`scripts/kit ci` before opening a pull request, and see [CONTRIBUTING.md](CONTRIBUTING.md). If you aren't
sure, open an issue first.

## Credits

Built for Laravel for Rust.

## Status and licence

Maintenance status: active. MIT licensed, see [LICENSE](LICENSE).

Community package, not affiliated with Laravel.
