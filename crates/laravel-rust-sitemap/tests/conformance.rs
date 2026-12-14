//! Sitemaps 0.9 conformance against an independent XML parser.

use laravel_rust_sitemap::{
    AlternateLink, ChangeFreq, LastMod, MAX_BYTES, MAX_ENTRIES, MAX_URL_LENGTH, Sitemap, SitemapError,
    SitemapIndex, SitemapIndexEntry, SitemapUrl,
};
use roxmltree::{Document, Node};

const SITEMAP_NS: &str = "http://www.sitemaps.org/schemas/sitemap/0.9";
const XHTML_NS: &str = "http://www.w3.org/1999/xhtml";
const HOME: &str = "https://example.com/";

fn child_text<'a>(parent: Node<'a, '_>, name: &str) -> Option<&'a str> {
    parent
        .children()
        .find(|child| child.has_tag_name((SITEMAP_NS, name)))?
        .text()
}

#[test]
fn sitemap_xml_has_ordered_namespaced_entries_and_escaped_values() -> Result<(), Box<dyn std::error::Error>> {
    let first_loc = "https://example.com/café?tag=one&tag=two's";
    let alternate_loc = "https://example.test/fr?tag=one&tag=two's";
    let first = SitemapUrl::new(first_loc)
        .with_lastmod(LastMod::parse("2024-02-29T05:30:45.123+01:00")?)
        .with_changefreq(ChangeFreq::Weekly)
        .with_priority(0.5)
        .with_alternate(AlternateLink::new("fr-FR", alternate_loc))
        .with_alternate(AlternateLink::new("x-default", HOME));
    let second = SitemapUrl::new(HOME);
    let mut sitemap = Sitemap::new().add(first.clone());
    sitemap.push(second.clone());
    assert_eq!(sitemap.urls(), &[first, second]);

    let xml = sitemap.render_xml()?;
    assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\""));
    assert!(xml.contains("tag=one&amp;tag=two&apos;s"));
    let document = Document::parse(&xml)?;
    let root = document.root_element();
    assert!(root.has_tag_name((SITEMAP_NS, "urlset")));
    assert_eq!(root.lookup_namespace_uri(Some("xhtml")), Some(XHTML_NS));

    let urls: Vec<_> = root.children().filter(Node::is_element).collect();
    assert_eq!(urls.len(), 2);
    assert!(urls.iter().all(|url| url.has_tag_name((SITEMAP_NS, "url"))));
    assert_eq!(child_text(urls[0], "loc"), Some(first_loc));
    assert_eq!(
        child_text(urls[0], "lastmod"),
        Some("2024-02-29T05:30:45.123+01:00")
    );
    assert_eq!(child_text(urls[0], "changefreq"), Some("weekly"));
    assert_eq!(child_text(urls[0], "priority"), Some("0.5"));
    let alternates: Vec<_> = urls[0]
        .children()
        .filter(|node| node.has_tag_name((XHTML_NS, "link")))
        .collect();
    assert_eq!(alternates.len(), 2);
    assert_eq!(alternates[0].attribute("rel"), Some("alternate"));
    assert_eq!(alternates[0].attribute("hreflang"), Some("fr-FR"));
    assert_eq!(alternates[0].attribute("href"), Some(alternate_loc));
    assert_eq!(alternates[1].attribute("rel"), Some("alternate"));
    assert_eq!(alternates[1].attribute("hreflang"), Some("x-default"));
    assert_eq!(alternates[1].attribute("href"), Some(HOME));
    assert_eq!(child_text(urls[1], "loc"), Some(HOME));
    assert_eq!(urls[1].children().filter(Node::is_element).count(), 1);
    Ok(())
}

#[test]
fn empty_documents_are_rejected_and_sitemap_without_alternates_omits_xhtml()
-> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(Sitemap::default().render_xml(), Err(SitemapError::EmptyDocument));
    assert_eq!(
        SitemapIndex::default().render_xml(),
        Err(SitemapError::EmptyDocument)
    );

    let xml = Sitemap::new().add(SitemapUrl::new(HOME)).render_xml()?;
    let document = Document::parse(&xml)?;
    let root = document.root_element();
    assert!(root.has_tag_name((SITEMAP_NS, "urlset")));
    assert_eq!(root.lookup_namespace_uri(Some("xhtml")), None);
    assert_eq!(root.children().filter(Node::is_element).count(), 1);
    assert!(!xml.contains("xmlns:xhtml"));
    Ok(())
}

#[test]
fn sitemap_index_preserves_locations_and_dates() -> Result<(), Box<dyn std::error::Error>> {
    let posts = "https://example.com/sitemap-posts.xml?lang=en&order=asc";
    let pages = "https://example.com/sitemap-pages.xml";
    let first = SitemapIndexEntry::new(posts).with_lastmod(LastMod::from_ymd(2026, 12, 14)?);
    let second = SitemapIndexEntry::new(pages);
    let mut index = SitemapIndex::new().add(first.clone());
    index.push(second.clone());
    assert_eq!(index.entries(), &[first, second]);

    let xml = index.render_xml()?;
    let document = Document::parse(&xml)?;
    let root = document.root_element();
    assert!(root.has_tag_name((SITEMAP_NS, "sitemapindex")));
    assert_eq!(root.lookup_namespace_uri(Some("xhtml")), None);
    let entries: Vec<_> = root.children().filter(Node::is_element).collect();
    assert_eq!(entries.len(), 2);
    assert!(
        entries
            .iter()
            .all(|entry| entry.has_tag_name((SITEMAP_NS, "sitemap")))
    );
    assert_eq!(child_text(entries[0], "loc"), Some(posts));
    assert_eq!(child_text(entries[0], "lastmod"), Some("2026-12-14"));
    assert_eq!(child_text(entries[1], "loc"), Some(pages));
    assert_eq!(child_text(entries[1], "lastmod"), None);
    Ok(())
}

fn render_location(location: &str) -> Result<String, SitemapError> {
    Sitemap::new().add(SitemapUrl::new(location)).render_xml()
}

#[test]
fn valid_absolute_iris_preserve_the_original_text() -> Result<(), Box<dyn std::error::Error>> {
    for location in [
        "https://[2001:db8::1]:8443/café?q=%F0%9F%8C%8D#first",
        "http://[::ffff:192.0.2.1]",
        "HTTPS://example.test:443/café/🌍",
        "https://é.example.test/?a=/b?c#d/e?f",
        "https://example.test/%5Bescaped%5D?q=%23first#second",
        "https://example.test/?q=\u{e000}",
    ] {
        let xml = render_location(location)?;
        let document = Document::parse(&xml)?;
        let page = document.root_element().first_element_child().unwrap();
        assert_eq!(child_text(page, "loc"), Some(location));
    }
    Ok(())
}

#[test]
fn malformed_locations_fail_in_urls_indexes_and_alternates() {
    for location in [
        "",
        "/relative",
        "ftp://example.com/page",
        "https:///page",
        "https://:443/page",
        "https://example.test:/",
        "https://example.test:65536/",
        "https://example.test:+80/",
        "https://example.test:port/",
        "https://[2001:db8:::1]/",
        "https://[2001:db8::1]extra/",
        "https://2001:db8::1/",
        "https://[example.test]/",
        "https://example.test/a[b",
        "https://example.test/a]b",
        "https://example.test/?a[]=1",
        "https://example.test/#a#b",
        "https://example.test/%",
        "https://example.test/%zz",
        "https://example.test/a%2",
        "https://example.test/a b",
        "https://example.test/a\tb",
        "https://example.test/a\u{7f}",
        "https://example.test/a\u{85}",
        "https://example.test/a\u{a0}",
        "https://example.test/a\u{fdd0}",
        "https://example.test/a\u{1ffff}",
        "https://example.test/\u{e000}",
        "https://example.test/a\\b",
        "https://example.test/a<b",
        "https://example.test/a\"b",
        "https://first@second@example.test/",
    ] {
        assert_eq!(
            render_location(location),
            Err(SitemapError::InvalidUrl),
            "{location:?}"
        );
        assert_eq!(
            SitemapIndex::new()
                .add(SitemapIndexEntry::new(location))
                .render_xml(),
            Err(SitemapError::InvalidUrl),
            "{location:?}"
        );
        let page = SitemapUrl::new(HOME).with_alternate(AlternateLink::new("fr", location));
        assert_eq!(
            Sitemap::new().add(page).render_xml(),
            Err(SitemapError::InvalidUrl),
            "{location:?}"
        );
    }
}

#[test]
fn url_length_boundary_counts_unicode_scalars_before_escaping() {
    for short in ["http://a/", "http://a.co"] {
        assert_eq!(render_location(short), Err(SitemapError::InvalidUrl), "{short}");
        assert_eq!(
            SitemapIndex::new()
                .add(SitemapIndexEntry::new(short))
                .render_xml(),
            Err(SitemapError::InvalidUrl),
            "{short}"
        );
    }
    let min_loc = "http://a.co/";
    assert_eq!(min_loc.chars().count(), 12);
    assert!(render_location(min_loc).is_ok());
    assert!(
        SitemapIndex::new()
            .add(SitemapIndexEntry::new(min_loc))
            .render_xml()
            .is_ok()
    );

    for part in ["a", "é", "&"] {
        let mut location = format!("{HOME}{}", part.repeat(MAX_URL_LENGTH - HOME.len() - 1));
        assert_eq!(location.chars().count(), 2047);
        assert!(render_location(&location).is_ok());
        location.push_str(part);
        assert_eq!(location.chars().count(), 2048);
        assert_eq!(render_location(&location), Err(SitemapError::InvalidUrl));
    }
}

#[test]
fn lastmod_accepts_sitemap_xsd_datetime_forms() -> Result<(), SitemapError> {
    for date in [
        "0001-01-01",
        "2000-02-29",
        "2024-02-29Z",
        "2024-02-29+14:00",
        "2024-02-29-14:00",
        "2024-02-29T00:00:00Z",
        "2024-02-29T23:59:59+14:00",
        "2024-02-29T23:59:59-14:00",
        "2024-02-29T23:59:59.0000123Z",
        "9999-12-31T23:59:59.9+00:00",
    ] {
        assert_eq!(LastMod::parse(date)?.as_str(), date);
    }
    for non_xsd in [
        "0001",
        "2026",
        "2024-02",
        "2024-02-29T00:00Z",
        "2024-02-29T09:30-05:00",
        "2024-02-29T23:59:59+23:59",
        "2024-02-29T23:59:59-14:01",
        "2024-02-29+14:01",
    ] {
        assert_eq!(
            LastMod::parse(non_xsd),
            Err(SitemapError::InvalidLastMod),
            "accepted non-XSD date {non_xsd}"
        );
    }
    Ok(())
}

#[test]
fn lastmod_rejects_malformed_dates_and_times() {
    for date in [
        "",
        "0000",
        "10000",
        "2024-00",
        "2024-13",
        "2024-2",
        "2024-01-00",
        "2024-04-31",
        "1900-02-29",
        "2023-02-29",
        "2024-02-29 ",
        "2024-02-29T",
        "2024T00:00Z",
        "2024-02T00:00Z",
        "2024-02-29t00:00Z",
        "2024-02-29T00:00z",
        "2024-02-29T00:00",
        "2024-02-29T24:00Z",
        "2024-02-29T00:60Z",
        "2024-02-29T00:00:60Z",
        "2024-02-29T00:00.1Z",
        "2024-02-29T00:00:01.Z",
        "2024-02-29T00:00:01.éZ",
        "2024-02-29T00:00:01+2400",
        "2024-02-29T00:00:01+24:00",
        "2024-02-29T00:00:01-00:60",
        "2024-02-29T00:00:01+00:00Z",
        "2024-02-29T00:00:01-01:00+00:00",
    ] {
        assert_eq!(
            LastMod::parse(date),
            Err(SitemapError::InvalidLastMod),
            "{date:?}"
        );
    }
    assert_eq!(LastMod::from_ymd(1900, 2, 29), Err(SitemapError::InvalidLastMod));
    assert_eq!(
        LastMod::from_ymd_hms_utc(2024, 2, 29, 0, 0, 60),
        Err(SitemapError::InvalidLastMod)
    );
}

#[test]
fn unix_seconds_cross_epoch_leap_days_and_year_limits() -> Result<(), SitemapError> {
    for (seconds, date) in [
        (-62_135_596_800, "0001-01-01T00:00:00Z"),
        (-1, "1969-12-31T23:59:59Z"),
        (0, "1970-01-01T00:00:00Z"),
        (951_782_400, "2000-02-29T00:00:00Z"),
        (951_868_799, "2000-02-29T23:59:59Z"),
        (253_402_300_799, "9999-12-31T23:59:59Z"),
    ] {
        assert_eq!(LastMod::from_unix_secs(seconds)?.as_str(), date);
    }
    for seconds in [i64::MIN, -62_135_596_801, 253_402_300_800, i64::MAX] {
        assert_eq!(
            LastMod::from_unix_secs(seconds),
            Err(SitemapError::InvalidLastMod)
        );
    }
    Ok(())
}

#[test]
fn priority_range_and_one_decimal_serialization() -> Result<(), Box<dyn std::error::Error>> {
    for (value, formatted) in [
        (0.0, "0.0"),
        (-0.0, "0.0"),
        (0.46, "0.5"),
        (0.5, "0.5"),
        (1.0, "1.0"),
    ] {
        let xml = Sitemap::new()
            .add(SitemapUrl::new(HOME).with_priority(value))
            .render_xml()?;
        let document = Document::parse(&xml)?;
        let page = document.root_element().first_element_child().unwrap();
        assert_eq!(child_text(page, "priority"), Some(formatted));
    }
    for value in [-0.1, 1.1, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            Sitemap::new()
                .add(SitemapUrl::new(HOME).with_priority(value))
                .render_xml(),
            Err(SitemapError::InvalidPriority)
        );
    }
    Ok(())
}

#[test]
fn hreflang_uses_rfc5646_syntax_including_grandfathered_and_fallback_tags() {
    let render = |tag: &str| {
        Sitemap::new()
            .add(SitemapUrl::new(HOME).with_alternate(AlternateLink::new(tag, "https://example.com/fr")))
            .render_xml()
    };

    for tag in [
        "en-US",
        "x-default",
        "X-DEFAULT",
        "i-klingon",
        "sgn-BE-FR",
        "zh-cmn-Hans-CN",
        "de-CH-1901",
        "es-419",
        "sl-rozaj-biske-1994",
        "en-u-ca-gregory-x-test",
        "x-private-use",
    ] {
        assert!(render(tag).is_ok(), "{tag}");
    }
    for tag in [
        "",
        "en_US",
        "en-u",
        "i-foo",
        "a",
        "en--US",
        "x",
        "en-ü",
        "en-US-US",
        "en-1234-1234",
        "en-abcde-ABCDE",
        "en-u-foo-U-bar",
        "en-x",
        "en-x-toolongggg",
    ] {
        assert_eq!(render(tag), Err(SitemapError::InvalidHreflang), "{tag}");
    }
}

#[test]
fn both_documents_enforce_the_entry_limit() {
    let mut sitemap = Sitemap::new();
    let mut index = SitemapIndex::new();
    for _ in 0..MAX_ENTRIES {
        sitemap.push(SitemapUrl::new(HOME));
        index.push(SitemapIndexEntry::new(HOME));
    }
    assert_eq!(sitemap.len(), 50_000);
    assert_eq!(index.len(), 50_000);
    assert!(sitemap.render_xml().is_ok());
    assert!(index.render_xml().is_ok());
    sitemap.push(SitemapUrl::new(HOME));
    index.push(SitemapIndexEntry::new(HOME));
    assert_eq!(sitemap.render_xml(), Err(SitemapError::TooManyEntries));
    assert_eq!(index.render_xml(), Err(SitemapError::TooManyEntries));
}

#[test]
fn both_documents_enforce_the_exact_uncompressed_byte_limit() -> Result<(), SitemapError> {
    let mut sitemap = Sitemap::new();
    let mut index = SitemapIndex::new();
    let escaped_url = format!("{HOME}{}", "&".repeat(MAX_URL_LENGTH - HOME.len() - 1));

    // Measure the document envelope and one entry from 1- and 2-entry documents, then fill
    // the remaining serialized bytes with locations that have controlled escaping expansion.
    let one_sitemap = render_location(&escaped_url)?.len();
    let two_sitemap = Sitemap::new()
        .add(SitemapUrl::new(escaped_url.clone()))
        .add(SitemapUrl::new(escaped_url.clone()))
        .render_xml()?
        .len();
    let sitemap_entry = two_sitemap - one_sitemap;
    let sitemap_envelope = one_sitemap - sitemap_entry;

    let one_index = SitemapIndex::new()
        .add(SitemapIndexEntry::new(escaped_url.clone()))
        .render_xml()?
        .len();
    let two_index = SitemapIndex::new()
        .add(SitemapIndexEntry::new(escaped_url.clone()))
        .add(SitemapIndexEntry::new(escaped_url.clone()))
        .render_xml()?
        .len();
    let index_entry = two_index - one_index;
    let index_envelope = one_index - index_entry;

    let sitemap_tail = render_location(HOME)?.len() - sitemap_envelope;
    let index_tail = SitemapIndex::new()
        .add(SitemapIndexEntry::new(HOME))
        .render_xml()?
        .len()
        - index_envelope;

    fn fill(envelope: usize, entry: usize, minimum_tail: usize) -> (usize, String) {
        let count = (MAX_BYTES - envelope - minimum_tail) / entry;
        let remaining = MAX_BYTES - envelope - count * entry - minimum_tail;
        // The leftover entry might need a few extra raw characters to make up the markup delta.
        let tail = format!("{HOME}{}{}", "&".repeat(remaining / 5), "a".repeat(remaining % 5));
        (count, tail)
    }

    let (page_count, page_tail) = fill(sitemap_envelope, sitemap_entry, sitemap_tail);
    for _ in 0..page_count {
        sitemap.push(SitemapUrl::new(escaped_url.clone()));
    }
    assert_eq!(
        sitemap
            .clone()
            .add(SitemapUrl::new(&page_tail))
            .render_xml()?
            .len(),
        MAX_BYTES
    );
    sitemap.push(SitemapUrl::new(format!("{page_tail}a")));
    assert_eq!(sitemap.render_xml(), Err(SitemapError::TooLarge));

    let (entry_count, entry_tail) = fill(index_envelope, index_entry, index_tail);
    for _ in 0..entry_count {
        index.push(SitemapIndexEntry::new(escaped_url.clone()));
    }
    assert_eq!(
        index
            .clone()
            .add(SitemapIndexEntry::new(&entry_tail))
            .render_xml()?
            .len(),
        MAX_BYTES
    );
    index.push(SitemapIndexEntry::new(format!("{entry_tail}a")));
    assert_eq!(index.render_xml(), Err(SitemapError::TooLarge));
    Ok(())
}
