//! Print a sitemap and sitemap index using the framework-free API.

use laravel_rust_sitemap::{
    AlternateLink, ChangeFreq, LastMod, Sitemap, SitemapError, SitemapIndex, SitemapIndexEntry, SitemapUrl,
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
