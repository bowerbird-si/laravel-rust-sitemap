//! Serve a sitemap index and a sitemap using Laravel for Rust routes.

use laravel::Application;
use laravel::http::{Response, StatusCode};
use laravel_rust_sitemap::{Sitemap, SitemapIndex, SitemapIndexEntry, SitemapUrl};

async fn index() -> Result<Response, StatusCode> {
    SitemapIndex::new()
        .add(SitemapIndexEntry::new("https://example.com/sitemap-posts.xml"))
        .to_response()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn posts() -> Result<Response, StatusCode> {
    Sitemap::new()
        .add(SitemapUrl::new("https://example.com/posts"))
        .to_response_with_cache_control("public, max-age=60")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    Application::configure()
        .with_routing(|routing, _| {
            routing.routes(|routes| {
                routes.get("/sitemap.xml", index);
                routes.get("/sitemap-posts.xml", posts);
            });
        })
        .create()
        .serve("127.0.0.1:8000")
        .await
}
