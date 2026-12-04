//! Map typed ESPN payloads onto the public models.

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::error::Error;

pub(crate) mod activity;
pub(crate) mod draft;
pub(crate) mod league;
pub(crate) mod matchup;
pub(crate) mod nfl;
pub(crate) mod player;
pub(crate) mod pro;
pub(crate) mod team;
pub(crate) mod transaction;

pub(crate) fn require<T>(v: Option<T>, what: &str) -> Result<T, Error> {
    v.ok_or_else(|| Error::decode(format!("{what} is missing")))
}

pub(crate) fn millis_to_utc(ms: i64) -> Result<OffsetDateTime, Error> {
    let secs = ms.div_euclid(1000);
    let nano = ms.rem_euclid(1000).saturating_mul(1_000_000);
    let nano = u32::try_from(nano).map_err(|_| Error::decode("timestamp out of range"))?;
    let base = OffsetDateTime::from_unix_timestamp(secs)
        .map_err(|_| Error::decode("timestamp out of range"))?;
    base.replace_nanosecond(nano)
        .map_err(|_| Error::decode("timestamp out of range"))
}

/// ESPN site.api dates: `2025-11-30T18:00:00Z` or `2025-11-30T18:00Z`.
pub(crate) fn parse_utc(s: &str) -> Result<OffsetDateTime, Error> {
    if let Ok(t) = OffsetDateTime::parse(s, &Rfc3339) {
        return Ok(t);
    }
    if let (Some(head), Some("Z")) = (s.get(..16), s.get(16..)) {
        let mut padded = String::with_capacity(20);
        padded.push_str(head);
        padded.push_str(":00Z");
        if let Ok(t) = OffsetDateTime::parse(&padded, &Rfc3339) {
            return Ok(t);
        }
    }
    Err(Error::decode("date is not RFC 3339 UTC"))
}
