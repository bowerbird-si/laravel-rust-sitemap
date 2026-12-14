use std::collections::HashSet;
use std::iter::Peekable;
use std::str::Split;

const GRANDFATHERED: &[&str] = &[
    "art-lojban",
    "cel-gaulish",
    "en-gb-oed",
    "i-ami",
    "i-bnn",
    "i-default",
    "i-enochian",
    "i-hak",
    "i-klingon",
    "i-lux",
    "i-mingo",
    "i-navajo",
    "i-pwn",
    "i-tao",
    "i-tay",
    "i-tsu",
    "no-bok",
    "no-nyn",
    "sgn-be-fr",
    "sgn-be-nl",
    "sgn-ch-de",
    "zh-guoyu",
    "zh-hakka",
    "zh-min",
    "zh-min-nan",
    "zh-xiang",
];

pub(super) fn valid(tag: &str) -> bool {
    if GRANDFATHERED.iter().any(|entry| entry.eq_ignore_ascii_case(tag)) {
        return true;
    }
    let mut parts = tag.split('-').peekable();
    let Some(language) = parts.next() else {
        return false;
    };
    if language.eq_ignore_ascii_case("x") {
        // This also accepts x-default as the sitemap fallback.
        return valid_private_use(parts);
    }
    if !(2..=8).contains(&language.len()) || !alpha(language) {
        return false;
    }

    if language.len() <= 3 {
        for _ in 0..3 {
            if parts.next_if(|part| part.len() == 3 && alpha(part)).is_none() {
                break;
            }
        }
    }
    parts.next_if(|part| part.len() == 4 && alpha(part));
    parts.next_if(|part| {
        (part.len() == 2 && alpha(part))
            || (part.len() == 3 && part.bytes().all(|byte| byte.is_ascii_digit()))
    });

    let mut seen = HashSet::new();
    while let Some(part) = parts.next_if(|part| variant(part)) {
        if !seen.insert(part.to_ascii_lowercase()) {
            return false;
        }
    }

    while let Some(singleton) = parts.next_if(|part| part.len() == 1 && alnum(part)) {
        if singleton.eq_ignore_ascii_case("x") {
            return valid_private_use(parts);
        }
        if !seen.insert(singleton.to_ascii_lowercase()) || !consume_extension(&mut parts) {
            return false;
        }
    }
    parts.next().is_none()
}

fn alpha(part: &str) -> bool {
    part.bytes().all(|byte| byte.is_ascii_alphabetic())
}

fn alnum(part: &str) -> bool {
    part.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

fn variant(part: &str) -> bool {
    match part.len() {
        4 => part.as_bytes()[0].is_ascii_digit() && alnum(part),
        5..=8 => alnum(part),
        _ => false,
    }
}

fn consume_extension(parts: &mut Peekable<Split<'_, char>>) -> bool {
    let mut has_subtag = false;
    while parts
        .next_if(|part| (2..=8).contains(&part.len()) && alnum(part))
        .is_some()
    {
        has_subtag = true;
    }
    has_subtag
}

fn valid_private_use(mut parts: Peekable<Split<'_, char>>) -> bool {
    parts.peek().is_some() && parts.all(|part| (1..=8).contains(&part.len()) && alnum(part))
}
