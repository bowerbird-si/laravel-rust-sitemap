//! Exercise sitemap responses through Laravel for Rust's application router.
#![cfg(feature = "laravel")]

use http_body_util::BodyExt as _;
use laravel::Application;
use laravel::axum::{body::Body, http::Request};
use laravel::config::Env;
use laravel::http::{Response, StatusCode};
use laravel_rust_sitemap::{Sitemap, SitemapError, SitemapIndex, SitemapIndexEntry, SitemapUrl};
use roxmltree::Document;
use tower::ServiceExt as _;

const SITEMAP_NS: &str = "http://www.sitemaps.org/schemas/sitemap/0.9";
const POSTS_LOCATION: &str = "https://example.com/sitemap-posts.xml";
const PAGE_LOCATION: &str = "https://example.com/posts?topic=rust&sort=new";

async fn index() -> Result<Response, StatusCode> {
    SitemapIndex::new()
        .add(SitemapIndexEntry::new(POSTS_LOCATION))
        .to_response()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

async fn posts() -> Result<Response, StatusCode> {
    Sitemap::new()
        .add(SitemapUrl::new(PAGE_LOCATION))
        .to_response_with_cache_control("private, max-age=60")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}

#[tokio::test]
async fn laravel_router_serves_both_documents_with_xml_headers() -> Result<(), Box<dyn std::error::Error>> {
    let router = Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            ("APP_URL", "https://example.com"),
        ]))
        .with_routing(|routing, _| {
            routing.routes(|routes| {
                routes.get("/sitemap.xml", index);
                routes.get("/sitemap-posts.xml", posts);
            });
        })
        .create()
        .into_router();

    for (path, root, cache, location) in [
        (
            "/sitemap.xml",
            "sitemapindex",
            "public, max-age=300",
            POSTS_LOCATION,
        ),
        (
            "/sitemap-posts.xml",
            "urlset",
            "private, max-age=60",
            PAGE_LOCATION,
        ),
    ] {
        let response = router
            .clone()
            .oneshot(Request::builder().uri(path).body(Body::empty())?)
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers()["content-type"],
            "application/xml; charset=utf-8"
        );
        assert_eq!(response.headers()["x-content-type-options"], "nosniff");
        assert_eq!(response.headers()["cache-control"], cache);
        let body = response.into_body().collect().await?.to_bytes();
        let xml = Document::parse(std::str::from_utf8(&body)?)?;
        assert!(xml.root_element().has_tag_name((SITEMAP_NS, root)));
        let loc = xml
            .descendants()
            .find(|node| node.has_tag_name((SITEMAP_NS, "loc")));
        assert_eq!(loc.and_then(|node| node.text()), Some(location));
    }
    Ok(())
}

#[test]
fn response_methods_share_the_default_and_allow_custom_caching() -> Result<(), SitemapError> {
    assert_eq!(
        Sitemap::new()
            .add(SitemapUrl::new(PAGE_LOCATION))
            .to_response()?
            .headers()["cache-control"],
        "public, max-age=300"
    );
    assert_eq!(
        SitemapIndex::new()
            .add(SitemapIndexEntry::new(POSTS_LOCATION))
            .to_response_with_cache_control("no-store")?
            .headers()["cache-control"],
        "no-store"
    );
    assert!(matches!(
        Sitemap::new().to_response(),
        Err(SitemapError::EmptyDocument)
    ));
    assert!(matches!(
        SitemapIndex::new().to_response(),
        Err(SitemapError::EmptyDocument)
    ));
    Ok(())
}

#[test]
fn response_methods_reject_invalid_cache_control_and_propagate_xml_errors() {
    for invalid in [
        "",
        " \t ",
        "no-store\r\nx-extra: value",
        "max-age=\0",
        "max-age=\u{7f}",
    ] {
        assert!(matches!(
            Sitemap::new().to_response_with_cache_control(invalid),
            Err(SitemapError::InvalidCacheControl)
        ));
        assert!(matches!(
            SitemapIndex::new().to_response_with_cache_control(invalid),
            Err(SitemapError::InvalidCacheControl)
        ));
    }
    assert!(matches!(
        Sitemap::new().add(SitemapUrl::new("/relative")).to_response(),
        Err(SitemapError::InvalidUrl)
    ));
    assert!(matches!(
        SitemapIndex::new()
            .add(SitemapIndexEntry::new("/relative"))
            .to_response(),
        Err(SitemapError::InvalidUrl)
    ));
}
