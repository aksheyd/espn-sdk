use std::fmt;
use std::time::Duration;

use smol_str::SmolStr;

/// Why ESPN returned HTTP 401.
///
/// This keys off whether cookies were **sent on that request**, not whether
/// the client currently stores cookies. A `site.api.espn.com` call never
/// sends cookies, even when they are stored.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthReason {
    /// `espn_s2` and `SWID` were included on this request.
    CookiesSent,
    /// This request had no cookie header. Cookies may still be stored on the
    /// client (for example a `site.api` call, or a fantasy call before
    /// `set_cookies`).
    CookiesNotSent,
}

impl fmt::Display for AuthReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CookiesSent => f.write_str("cookies were sent on this request"),
            Self::CookiesNotSent => f.write_str("cookies were not sent on this request"),
        }
    }
}

/// A mapping failure. The ESPN JSON body is never stored or displayed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DecodeError {
    what: SmolStr,
    field: Option<SmolStr>,
}

impl DecodeError {
    pub(crate) fn new(what: impl Into<SmolStr>) -> Self {
        Self {
            what: what.into(),
            field: None,
        }
    }

    /// The ESPN field that no longer has its known type, such as
    /// `teams[0].record`. [`None`] when the failure is not about one field.
    pub fn field(&self) -> Option<&str> {
        self.field.as_deref()
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.what)
    }
}

impl std::error::Error for DecodeError {}

/// Failure from a read.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("ESPN returned 401 ({reason})")]
    Unauthorized { reason: AuthReason },

    /// Fantasy-origin 401 on a request that included cookies.
    #[error("ESPN league is not visible with the cookies sent on this request")]
    LeagueNotVisible,

    #[error("ESPN returned 404")]
    NotFound,

    /// A player card for a player id ESPN does not have.
    #[error("ESPN has no player with that id")]
    PlayerNotFound,

    #[error("ESPN returned 403")]
    Forbidden,

    /// `retry_after` is the wait ESPN asked for, when it sent one.
    #[error("{}", rate_limited_msg(.retry_after))]
    RateLimited { retry_after: Option<Duration> },

    #[error("ESPN returned HTTP {status}")]
    Status { status: u16 },

    #[error("ESPN redirected; redirects are disabled")]
    Redirect,

    #[error("request timed out")]
    Timeout,

    #[error("connection failed")]
    Connect,

    #[error("request failed")]
    Request,

    #[error("ESPN response could not be decoded: {0}")]
    Decode(#[source] Box<DecodeError>),

    #[error("cookie values contain a character that is not a cookie-octet")]
    InvalidCookies,

    #[error("proxy is not a valid http or https URL")]
    InvalidProxy,

    #[error("NFL scoreboard date window is not a valid YYYYMMDD range")]
    InvalidDateWindow,

    #[error("transaction week range is longer than a season or start is after end")]
    InvalidWeekRange,

    #[error("transaction type is not one the SDK knows")]
    InvalidTransactionType,

    #[error("scoring is not standard or ppr")]
    InvalidScoring,

    #[error("player filter has an unknown position, team, or sort, or a limit of 0")]
    InvalidPlayerFilter,

    /// `total` is `Some` only when ESPN sent `x-fantasy-filter-player-count`.
    #[error("{}", page_cap_msg(.pages, .fetched, .total))]
    PageCap {
        pages: u32,
        fetched: u32,
        total: Option<u32>,
    },

    #[error("this method needs a league id; use Client::new(league_id)")]
    MissingLeagueId,
}

fn rate_limited_msg(retry_after: &Option<Duration>) -> String {
    match retry_after {
        Some(wait) => format!("ESPN returned 429; retry after {}s", wait.as_secs()),
        None => "ESPN returned 429".to_owned(),
    }
}

fn page_cap_msg(pages: &u32, fetched: &u32, total: &Option<u32>) -> String {
    match total {
        Some(t) => {
            format!("stopped after {pages} pages ({fetched} players); ESPN reports at least {t}")
        }
        None => format!(
            "stopped after {pages} pages ({fetched} players); ESPN did not report a player count"
        ),
    }
}

impl Error {
    /// A stable name for this failure, the same in Rust, Python, and Node.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unauthorized { .. } => "UNAUTHORIZED",
            Self::LeagueNotVisible => "LEAGUE_NOT_VISIBLE",
            Self::NotFound => "NOT_FOUND",
            Self::PlayerNotFound => "PLAYER_NOT_FOUND",
            Self::Forbidden => "FORBIDDEN",
            Self::RateLimited { .. } => "RATE_LIMITED",
            Self::Status { .. } => "HTTP_STATUS",
            Self::Redirect => "REDIRECT",
            Self::Timeout => "TIMEOUT",
            Self::Connect => "CONNECT",
            Self::Request => "REQUEST",
            Self::Decode(_) => "DECODE",
            Self::InvalidCookies => "INVALID_COOKIES",
            Self::InvalidProxy => "INVALID_PROXY",
            Self::InvalidDateWindow => "INVALID_DATE_WINDOW",
            Self::InvalidWeekRange => "INVALID_WEEK_RANGE",
            Self::InvalidTransactionType => "INVALID_TRANSACTION_TYPE",
            Self::InvalidScoring => "INVALID_SCORING",
            Self::InvalidPlayerFilter => "INVALID_PLAYER_FILTER",
            Self::PageCap { .. } => "PAGE_CAP",
            Self::MissingLeagueId => "MISSING_LEAGUE_ID",
        }
    }

    /// The HTTP status ESPN returned, when the failure is an HTTP status.
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Unauthorized { .. } | Self::LeagueNotVisible => Some(401),
            Self::Forbidden => Some(403),
            Self::NotFound => Some(404),
            Self::RateLimited { .. } => Some(429),
            Self::Status { status } => Some(*status),
            _ => None,
        }
    }

    pub(crate) fn decode(what: impl Into<SmolStr>) -> Self {
        Self::Decode(Box::new(DecodeError::new(what)))
    }

    pub(crate) fn decode_at(what: &str, field: String, found: &str) -> Self {
        let message = if field.is_empty() {
            format!("{what}: unexpected {found}")
        } else {
            format!("{what}: unexpected {found} at {field}")
        };
        Self::Decode(Box::new(DecodeError {
            what: message.into(),
            field: (!field.is_empty()).then(|| field.into()),
        }))
    }

    pub(crate) fn from_status(status: u16, cookies_sent: bool, fantasy_origin: bool) -> Self {
        match status {
            401 if cookies_sent && fantasy_origin => Self::LeagueNotVisible,
            401 => Self::Unauthorized {
                reason: if cookies_sent {
                    AuthReason::CookiesSent
                } else {
                    AuthReason::CookiesNotSent
                },
            },
            403 => Self::Forbidden,
            404 => Self::NotFound,
            429 => Self::RateLimited { retry_after: None },
            other => Self::Status { status: other },
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(err: reqwest::Error) -> Self {
        // Do not keep the reqwest error: its Display can include the URL
        // and, depending on version, request metadata.
        if err.is_timeout() {
            Self::Timeout
        } else if err.is_connect() {
            Self::Connect
        } else if err.is_redirect() {
            Self::Redirect
        } else {
            Self::Request
        }
    }
}
