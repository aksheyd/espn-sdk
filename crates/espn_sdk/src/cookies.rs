//! In-memory ESPN cookies. Values are never logged, displayed, or Debug'd.
//! Octet ranges come from `data/cookies.yaml`. Header names from `data/http.yaml`.

use crate::generated::cookies as cookie_cfg;
use crate::generated::http as http_cfg;
use crate::Error;

pub(crate) fn is_cookie_octet(b: u8) -> bool {
    cookie_cfg::is_cookie_octet(b)
}

pub(crate) fn cookie_value_ok(value: &str) -> bool {
    !value.is_empty() && value.as_bytes().iter().copied().all(is_cookie_octet)
}

/// Pair stored on a [`crate::Client`]. Not `Debug`/`Display` on purpose.
#[derive(Clone)]
pub(crate) struct Cookies {
    espn_s2: String,
    swid: String,
}

impl Cookies {
    pub(crate) fn parse(espn_s2: &str, swid: &str) -> Result<Self, Error> {
        if cookie_value_ok(espn_s2) && cookie_value_ok(swid) {
            Ok(Self {
                espn_s2: espn_s2.to_owned(),
                swid: swid.to_owned(),
            })
        } else {
            Err(Error::InvalidCookies)
        }
    }

    /// Values as given. No encoding.
    pub(crate) fn header_value(&self) -> String {
        let s2 = http_cfg::COOKIE_ESPN_S2;
        let swid = http_cfg::COOKIE_SWID;
        let mut out = String::with_capacity(
            s2.len() + 1 + self.espn_s2.len() + 2 + swid.len() + 1 + self.swid.len() + 1,
        );
        out.push_str(s2);
        out.push('=');
        out.push_str(&self.espn_s2);
        out.push_str("; ");
        out.push_str(swid);
        out.push('=');
        out.push_str(&self.swid);
        out.push(';');
        out
    }
}

impl std::fmt::Debug for Cookies {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cookies").finish_non_exhaustive()
    }
}
