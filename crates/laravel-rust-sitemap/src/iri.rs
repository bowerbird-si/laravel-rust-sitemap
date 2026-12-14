use std::net::Ipv6Addr;

use crate::{MAX_URL_LENGTH, SitemapError};

const MIN_LOC_LENGTH: usize = 12;

pub(super) fn validate_loc(value: &str) -> Result<(), SitemapError> {
    if value.chars().take(MIN_LOC_LENGTH).count() < MIN_LOC_LENGTH {
        return Err(SitemapError::InvalidUrl);
    }
    validate(value)
}

pub(super) fn validate(value: &str) -> Result<(), SitemapError> {
    if value.chars().take(MAX_URL_LENGTH).count() == MAX_URL_LENGTH || !valid_iri(value) {
        return Err(SitemapError::InvalidUrl);
    }
    Ok(())
}

fn valid_iri(value: &str) -> bool {
    let Some((scheme, rest)) = value.split_once("://") else {
        return false;
    };
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return false;
    }

    let end_of_authority = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(end_of_authority);
    if !valid_authority(authority) {
        return false;
    }

    let (path_query, fragment) = split_component(tail, '#');
    let (path, query) = split_component(path_query, '?');
    valid_chars(path, ":@/", false)
        && valid_chars(query, ":@/?", true)
        && valid_chars(fragment, ":@/?", false)
}

fn split_component(value: &str, delimiter: char) -> (&str, &str) {
    value.split_once(delimiter).unwrap_or((value, ""))
}

fn valid_authority(authority: &str) -> bool {
    let host_port = if let Some((user_info, host_port)) = authority.split_once('@') {
        if !valid_chars(user_info, ":", false) {
            return false;
        }
        host_port
    } else {
        authority
    };

    if let Some(ip_literal) = host_port.strip_prefix('[') {
        let Some((address, port)) = ip_literal.split_once(']') else {
            return false;
        };
        return address.parse::<Ipv6Addr>().is_ok()
            && (port.is_empty() || port.strip_prefix(':').is_some_and(valid_port));
    }

    let (host, port) = match host_port.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (host_port, None),
    };
    !host.is_empty() && valid_chars(host, "", false) && port.is_none_or(valid_port)
}

fn valid_port(port: &str) -> bool {
    port.bytes().all(|byte| byte.is_ascii_digit()) && port.parse::<u16>().is_ok()
}

fn valid_chars(value: &str, delimiters: &str, allow_private_use: bool) -> bool {
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        if ch == '%' {
            if !chars.next().is_some_and(|digit| digit.is_ascii_hexdigit())
                || !chars.next().is_some_and(|digit| digit.is_ascii_hexdigit())
            {
                return false;
            }
        } else if !(ch.is_ascii_alphanumeric()
            || "-._~!$&'()*+,;=".contains(ch)
            || delimiters.contains(ch)
            || universal_char(ch)
            || (allow_private_use && private_use_char(ch)))
        {
            return false;
        }
    }
    true
}

fn universal_char(ch: char) -> bool {
    // RFC 3987 ucschar, with whitespace excluded from sitemap locations.
    if ch.is_ascii() || ch.is_whitespace() {
        return false;
    }
    let code = u32::from(ch);
    matches!(code, 0xA0..=0xD7FF | 0xF900..=0xFDCF | 0xFDF0..=0xFFEF | 0xE1000..=0xEFFFD)
        || ((0x10000..=0xDFFFD).contains(&code) && (code & 0xFFFF) <= 0xFFFD)
}

fn private_use_char(ch: char) -> bool {
    matches!(u32::from(ch), 0xE000..=0xF8FF | 0xF0000..=0xFFFFD | 0x100000..=0x10FFFD)
}
