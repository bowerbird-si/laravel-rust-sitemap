use crate::SitemapError;

/// A validated W3C Datetime value with a year from 0001 through 9999.
///
/// ~~~
/// use laravel_rust_sitemap::LastMod;
/// let updated = LastMod::parse("2024-02-29T12:30:45.25+01:00")?;
/// assert_eq!(updated.as_str(), "2024-02-29T12:30:45.25+01:00");
/// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
/// ~~~
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LastMod(String);

impl LastMod {
    /// Create a calendar date, validating the month, day, and leap year.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::LastMod;
    /// assert_eq!(LastMod::from_ymd(2024, 2, 29)?.as_str(), "2024-02-29");
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    pub fn from_ymd(year: i32, month: u8, day: u8) -> Result<Self, SitemapError> {
        if !valid_date(year, month, day) {
            return Err(SitemapError::InvalidLastMod);
        }
        Ok(Self(format!("{year:04}-{month:02}-{day:02}")))
    }

    /// Create a UTC date and time with second precision. The seconds range is 0 through 59.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::LastMod;
    /// assert_eq!(LastMod::from_ymd_hms_utc(2026, 12, 14, 9, 0, 0)?.as_str(), "2026-12-14T09:00:00Z");
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    pub fn from_ymd_hms_utc(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: u8,
    ) -> Result<Self, SitemapError> {
        if !valid_date(year, month, day) || hour > 23 || minute > 59 || second > 59 {
            return Err(SitemapError::InvalidLastMod);
        }
        Ok(Self(format!(
            "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z"
        )))
    }

    /// Convert Unix seconds into a UTC timestamp, including supported dates before 1970.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::LastMod;
    /// assert_eq!(LastMod::from_unix_secs(-1)?.as_str(), "1969-12-31T23:59:59Z");
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    pub fn from_unix_secs(secs: i64) -> Result<Self, SitemapError> {
        const FIRST_SECOND: i64 = -62_135_596_800;
        const LAST_SECOND: i64 = 253_402_300_799;
        const SECONDS_PER_DAY: i64 = 86_400;
        const DAYS_PER_CYCLE: i64 = 146_097;

        if !(FIRST_SECOND..=LAST_SECOND).contains(&secs) {
            return Err(SitemapError::InvalidLastMod);
        }

        // Skip complete 400-year Gregorian cycles from 0001-01-01.
        let elapsed = secs - FIRST_SECOND;
        let days = elapsed / SECONDS_PER_DAY;
        let mut year = 1 + (days / DAYS_PER_CYCLE) as i32 * 400;
        let mut day_of_year = days % DAYS_PER_CYCLE;
        loop {
            let days_in_year = if leap_year(year) { 366 } else { 365 };
            if day_of_year < days_in_year {
                break;
            }
            day_of_year -= days_in_year;
            year += 1;
        }

        let mut month = 1;
        let mut month_days = i64::from(days_in_month(year, month));
        while day_of_year >= month_days {
            day_of_year -= month_days;
            month += 1;
            month_days = i64::from(days_in_month(year, month));
        }
        let time = elapsed % SECONDS_PER_DAY;
        Self::from_ymd_hms_utc(
            year,
            month,
            (day_of_year + 1) as u8,
            (time / 3600) as u8,
            (time % 3600 / 60) as u8,
            (time % 60) as u8,
        )
    }

    /// Parse and preserve a Sitemaps 0.9 XSD-compatible W3C Datetime value.
    ///
    /// Supports complete calendar dates (`YYYY-MM-DD`, with optional `Z` or signed
    /// `hh:mm` timezone offset within `±14:00`) and complete date-times with seconds
    /// (`YYYY-MM-DDThh:mm:ss`, optional `.fraction`, and required `Z` or `±hh:mm`
    /// timezone offset within `±14:00`), matching the `xsd:date` and `xsd:dateTime`
    /// union in the Sitemaps 0.9 schemas.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::LastMod;
    /// assert_eq!(LastMod::parse("2026-12-14T09:30:00-05:00")?.as_str(), "2026-12-14T09:30:00-05:00");
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    pub fn parse(value: &str) -> Result<Self, SitemapError> {
        let valid = match value.split_once('T') {
            Some((date, time)) => parse_complete_date(date).is_some() && valid_time(time),
            None => valid_date_with_optional_tz(value),
        };
        if !valid {
            return Err(SitemapError::InvalidLastMod);
        }
        Ok(Self(value.to_owned()))
    }

    /// Borrow the exact serialized value.
    ///
    /// ~~~
    /// use laravel_rust_sitemap::LastMod;
    /// assert_eq!(LastMod::parse("2026-12-14")?.as_str(), "2026-12-14");
    /// # Ok::<(), laravel_rust_sitemap::SitemapError>(())
    /// ~~~
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

fn leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn valid_date(year: i32, month: u8, day: u8) -> bool {
    (1..=9999).contains(&year) && (1..=days_in_month(year, month)).contains(&day)
}

fn parse_complete_date(date: &str) -> Option<()> {
    if date.len() != 10 {
        return None;
    }
    let mut parts = date.split('-');
    let year = i32::from(number(parts.next()?, 4)?);
    let month = number(parts.next()?, 2)? as u8;
    let day = number(parts.next()?, 2)? as u8;
    (parts.next().is_none() && valid_date(year, month, day)).then_some(())
}

fn valid_date_with_optional_tz(value: &str) -> bool {
    let Some(date) = value.get(..10) else {
        return false;
    };
    if parse_complete_date(date).is_none() {
        return false;
    }
    let tz = &value[10..];
    if tz.is_empty() {
        return true;
    }
    valid_timezone(tz)
}

fn number(value: &str, width: usize) -> Option<u16> {
    if value.len() == width && value.bytes().all(|byte| byte.is_ascii_digit()) {
        value.parse().ok()
    } else {
        None
    }
}

fn valid_time(time: &str) -> bool {
    let (clock, tz) = if let Some(clock) = time.strip_suffix('Z') {
        (clock, "Z")
    } else if let Some(pos) = time.rfind(['+', '-']) {
        (&time[..pos], &time[pos..])
    } else {
        return false;
    };
    if !valid_timezone(tz) {
        return false;
    }

    let Some(hour_minute) = clock.get(..5) else {
        return false;
    };
    if !valid_hour_minute(hour_minute) {
        return false;
    }
    let Some(seconds) = clock[5..].strip_prefix(':') else {
        return false;
    };
    let (whole, fraction) = match seconds.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (seconds, None),
    };
    number(whole, 2).is_some_and(|second| second <= 59)
        && fraction
            .is_none_or(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
}

fn valid_timezone(tz: &str) -> bool {
    if tz == "Z" {
        return true;
    }
    let Some(offset) = tz.strip_prefix('+').or_else(|| tz.strip_prefix('-')) else {
        return false;
    };
    offset.split_once(':').is_some_and(|(hour, minute)| {
        let Some(h) = number(hour, 2) else {
            return false;
        };
        let Some(m) = number(minute, 2) else {
            return false;
        };
        (h < 14 && m <= 59) || (h == 14 && m == 0)
    })
}

fn valid_hour_minute(value: &str) -> bool {
    value.split_once(':').is_some_and(|(hour, minute)| {
        number(hour, 2).is_some_and(|hour| hour <= 23) && number(minute, 2).is_some_and(|minute| minute <= 59)
    })
}
