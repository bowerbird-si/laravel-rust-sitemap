use crate::{MAX_BYTES, MAX_ENTRIES, SitemapError, SitemapIndexEntry, SitemapUrl, iri, language};

const XML_DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
const SITEMAP_NAMESPACE: &str = " xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"";
const XHTML_NAMESPACE: &str = " xmlns:xhtml=\"http://www.w3.org/1999/xhtml\"";

pub(super) fn sitemap(urls: &[SitemapUrl]) -> Result<String, SitemapError> {
    let mut xml = Xml::new(urls.len())?;
    xml.push("<urlset")?;
    xml.push(SITEMAP_NAMESPACE)?;
    if urls.iter().any(|url| !url.alternates.is_empty()) {
        xml.push(XHTML_NAMESPACE)?;
    }
    xml.push(">\n")?;

    for url in urls {
        xml.push("  <url>\n")?;
        iri::validate_loc(&url.loc)?;
        xml.element("loc", &url.loc)?;
        if let Some(lastmod) = &url.lastmod {
            xml.element("lastmod", lastmod.as_str())?;
        }
        if let Some(changefreq) = url.changefreq {
            xml.element("changefreq", changefreq.as_str())?;
        }
        if let Some(priority) = url.priority {
            if !(0.0..=1.0).contains(&priority) {
                return Err(SitemapError::InvalidPriority);
            }
            xml.element("priority", &format!("{:.1}", priority.abs()))?;
        }
        for alternate in &url.alternates {
            if !language::valid(&alternate.hreflang) {
                return Err(SitemapError::InvalidHreflang);
            }
            iri::validate(&alternate.href)?;
            xml.push("    <xhtml:link rel=\"alternate\" hreflang=\"")?;
            xml.escape(&alternate.hreflang)?;
            xml.push("\" href=\"")?;
            xml.escape(&alternate.href)?;
            xml.push("\"/>\n")?;
        }
        xml.push("  </url>\n")?;
    }

    xml.push("</urlset>\n")?;
    Ok(xml.0)
}

pub(super) fn index(entries: &[SitemapIndexEntry]) -> Result<String, SitemapError> {
    let mut xml = Xml::new(entries.len())?;
    xml.push("<sitemapindex")?;
    xml.push(SITEMAP_NAMESPACE)?;
    xml.push(">\n")?;

    for entry in entries {
        xml.push("  <sitemap>\n")?;
        iri::validate_loc(&entry.loc)?;
        xml.element("loc", &entry.loc)?;
        if let Some(lastmod) = &entry.lastmod {
            xml.element("lastmod", lastmod.as_str())?;
        }
        xml.push("  </sitemap>\n")?;
    }

    xml.push("</sitemapindex>\n")?;
    Ok(xml.0)
}

struct Xml(String);

impl Xml {
    fn new(entries: usize) -> Result<Self, SitemapError> {
        if entries == 0 {
            return Err(SitemapError::EmptyDocument);
        }
        if entries > MAX_ENTRIES {
            return Err(SitemapError::TooManyEntries);
        }
        Ok(Self(XML_DECLARATION.to_owned()))
    }

    fn push(&mut self, value: &str) -> Result<(), SitemapError> {
        if value.len() > MAX_BYTES - self.0.len() {
            return Err(SitemapError::TooLarge);
        }
        self.0.push_str(value);
        Ok(())
    }

    fn element(&mut self, name: &str, value: &str) -> Result<(), SitemapError> {
        self.push("    <")?;
        self.push(name)?;
        self.push(">")?;
        self.escape(value)?;
        self.push("</")?;
        self.push(name)?;
        self.push(">\n")
    }

    fn escape(&mut self, value: &str) -> Result<(), SitemapError> {
        let mut start = 0;
        for (index, ch) in value.char_indices() {
            let entity = match ch {
                '&' => "&amp;",
                '<' => "&lt;",
                '>' => "&gt;",
                '"' => "&quot;",
                '\'' => "&apos;",
                _ => continue,
            };
            self.push(&value[start..index])?;
            self.push(entity)?;
            start = index + ch.len_utf8();
        }
        self.push(&value[start..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_all_five_xml_entities() -> Result<(), SitemapError> {
        let mut xml = Xml(String::new());
        xml.escape("é&<>\"'🌍")?;
        assert_eq!(xml.0, "é&amp;&lt;&gt;&quot;&apos;🌍");
        Ok(())
    }
}
