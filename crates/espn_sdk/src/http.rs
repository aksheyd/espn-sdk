use std::fmt;
use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderValue, COOKIE, RETRY_AFTER};
use reqwest::{Client as ReqwestClient, Method, Proxy, Url};
use time::format_description::well_known::Rfc2822;
use time::OffsetDateTime;

use crate::cookies::Cookies;
use crate::error::Error;
use crate::generated::http as http_cfg;

#[derive(Clone, Debug)]
pub(crate) struct Origins {
    pub fantasy: Url,
    pub communication: Url,
    pub site: Url,
}

impl Origins {
    pub(crate) fn production() -> Result<Self, Error> {
        Ok(Self {
            fantasy: parse_origin(http_cfg::FANTASY_ORIGIN)?,
            communication: parse_origin(http_cfg::COMMUNICATION_ORIGIN)?,
            site: parse_origin(http_cfg::SITE_ORIGIN)?,
        })
    }

    #[cfg(test)]
    pub(crate) fn parse(fantasy: &str, communication: &str, site: &str) -> Result<Self, Error> {
        Ok(Self {
            fantasy: parse_origin(fantasy)?,
            communication: parse_origin(communication)?,
            site: parse_origin(site)?,
        })
    }

    pub(crate) fn is_fantasy(&self, url: &Url) -> bool {
        same_origin(url, &self.fantasy) || same_origin(url, &self.communication)
    }
}

fn parse_origin(s: &str) -> Result<Url, Error> {
    let url = Url::parse(s).map_err(|_| Error::Request)?;
    if url.cannot_be_a_base() || url.host_str().is_none() {
        return Err(Error::Request);
    }
    Ok(url)
}

fn same_origin(a: &Url, b: &Url) -> bool {
    a.scheme() == b.scheme()
        && a.host() == b.host()
        && a.port_or_known_default() == b.port_or_known_default()
}

#[derive(Clone)]
pub(crate) struct Http {
    client: ReqwestClient,
    origins: Origins,
    request_timeout: Duration,
    connect_timeout: Duration,
    pub(crate) max_retries: u32,
    retry_base: Duration,
}

/// The proxy URL can hold a password, so the inner client is not shown.
impl fmt::Debug for Http {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Http")
            .field("origins", &self.origins)
            .field("max_retries", &self.max_retries)
            .finish_non_exhaustive()
    }
}

struct Failure {
    error: Error,
    retry_after: Option<Duration>,
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self {
            error,
            retry_after: None,
        }
    }
}

/// Response bytes plus the optional kona player-count header.
/// JSON parse happens off the async runtime in [`crate::client::Client`].
#[derive(Debug)]
pub(crate) struct GetBody {
    pub bytes: Vec<u8>,
    pub player_count: Option<u32>,
}

impl Http {
    pub(crate) fn production() -> Result<Self, Error> {
        Self::with_timings(
            Origins::production()?,
            http_cfg::REQUEST_TIMEOUT,
            http_cfg::CONNECT_TIMEOUT,
            http_cfg::RETRY_BASE,
        )
    }

    pub(crate) fn with_timings(
        origins: Origins,
        request_timeout: Duration,
        connect_timeout: Duration,
        retry_base: Duration,
    ) -> Result<Self, Error> {
        Ok(Self {
            client: build_client(request_timeout, connect_timeout, None)?,
            origins,
            request_timeout,
            connect_timeout,
            max_retries: http_cfg::MAX_RETRIES,
            retry_base,
        })
    }

    /// Send every request through `proxy`.
    pub(crate) fn with_proxy(mut self, proxy: &str) -> Result<Self, Error> {
        let url = Url::parse(proxy).map_err(|_| Error::InvalidProxy)?;
        if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
            return Err(Error::InvalidProxy);
        }
        let proxy = Proxy::all(url).map_err(|_| Error::InvalidProxy)?;
        self.client = build_client(self.request_timeout, self.connect_timeout, Some(proxy))?;
        Ok(self)
    }

    pub(crate) fn fantasy_url(&self, path: &str) -> Result<Url, Error> {
        join(&self.origins.fantasy, path)
    }

    pub(crate) fn communication_url(&self, path: &str) -> Result<Url, Error> {
        join(&self.origins.communication, path)
    }

    pub(crate) fn site_url(&self, path: &str) -> Result<Url, Error> {
        join(&self.origins.site, path)
    }

    /// GET. Cookies are attached only when the request origin is a fantasy
    /// origin (reads or communication). `site.api` never gets them. Status
    /// mapping lives only here.
    /// JSON parse runs on a blocking thread.
    ///
    /// A brief failure is retried up to `max_retries` times.
    pub(crate) async fn get(
        &self,
        url: Url,
        cookies: Option<&Cookies>,
        extra_headers: Option<HeaderMap>,
    ) -> Result<GetBody, Error> {
        let mut attempt = 0;
        loop {
            let failure = match self
                .get_once(url.clone(), cookies, extra_headers.clone())
                .await
            {
                Ok(body) => return Ok(body),
                Err(failure) => failure,
            };
            let Some(wait) = self.retry_wait(&failure, attempt) else {
                return Err(failure.error);
            };
            tokio::time::sleep(wait).await;
            attempt += 1;
        }
    }

    /// How long to wait before the next try, or [`None`] to give up. A 429 is
    /// retried only when ESPN says how long to wait. A timeout is not retried,
    /// because the caller has already waited the full limit.
    fn retry_wait(&self, failure: &Failure, attempt: u32) -> Option<Duration> {
        if attempt >= self.max_retries {
            return None;
        }
        let backoff = self
            .retry_base
            .saturating_mul(4u32.saturating_pow(attempt))
            .min(http_cfg::RETRY_AFTER_MAX);
        let wait = match failure.error {
            Error::Connect | Error::Request => backoff,
            Error::Status {
                status: 502..=504, ..
            } => failure.retry_after.unwrap_or(backoff),
            Error::RateLimited { .. } => failure.retry_after?,
            _ => return None,
        };
        (wait <= http_cfg::RETRY_AFTER_MAX).then_some(wait)
    }

    async fn get_once(
        &self,
        url: Url,
        cookies: Option<&Cookies>,
        extra_headers: Option<HeaderMap>,
    ) -> Result<GetBody, Failure> {
        let cookies_sent = cookies.is_some() && self.origins.is_fantasy(&url);
        let fantasy_origin = self.origins.is_fantasy(&url);
        let mut req = self.client.request(Method::GET, url);
        if cookies_sent {
            if let Some(c) = cookies {
                let value =
                    HeaderValue::from_str(&c.header_value()).map_err(|_| Error::InvalidCookies)?;
                req = req.header(COOKIE, value);
            }
        }
        if let Some(headers) = extra_headers {
            req = req.headers(headers);
        }
        let response = req.send().await.map_err(Error::from)?;
        let status = response.status();
        if status.is_redirection() {
            return Err(Error::Redirect.into());
        }
        if !status.is_success() {
            let retry_after = retry_after(response.headers());
            let error = match Error::from_status(status.as_u16(), cookies_sent, fantasy_origin) {
                Error::RateLimited { .. } => Error::RateLimited { retry_after },
                other => other,
            };
            return Err(Failure { error, retry_after });
        }
        let player_count = response
            .headers()
            .get(http_cfg::PLAYER_COUNT_HEADER)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse().ok());
        let bytes = response.bytes().await.map_err(Error::from)?;
        Ok(GetBody {
            bytes: bytes.to_vec(),
            player_count,
        })
    }
}

fn build_client(
    request_timeout: Duration,
    connect_timeout: Duration,
    proxy: Option<Proxy>,
) -> Result<ReqwestClient, Error> {
    let builder = ReqwestClient::builder()
        .user_agent(format!(
            "{}/{}",
            http_cfg::USER_AGENT,
            env!("CARGO_PKG_VERSION")
        ))
        .timeout(request_timeout)
        .connect_timeout(connect_timeout)
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy();
    match proxy {
        Some(proxy) => builder.proxy(proxy),
        None => builder,
    }
    .build()
    .map_err(|_| Error::Request)
}

/// `Retry-After` as seconds or an HTTP date. A date in the past is zero.
fn retry_after(headers: &HeaderMap) -> Option<Duration> {
    let value = headers.get(RETRY_AFTER)?.to_str().ok()?.trim();
    if let Ok(secs) = value.parse() {
        return Some(Duration::from_secs(secs));
    }
    let at = OffsetDateTime::parse(value, &Rfc2822).ok()?;
    let wait = at - OffsetDateTime::now_utc();
    Some(wait.try_into().unwrap_or(Duration::ZERO))
}

fn join(origin: &Url, path: &str) -> Result<Url, Error> {
    origin.join(path).map_err(|_| Error::Request)
}

/// Escape every non-ASCII character as `\u`. ESPN misreads raw UTF-8 in a
/// header, so a name such as `Piñeiro` would match nobody.
fn ascii_json(json: &str) -> String {
    let mut out = String::with_capacity(json.len());
    let mut units = [0; 2];
    for c in json.chars() {
        if c.is_ascii() {
            out.push(c);
        } else {
            for unit in c.encode_utf16(&mut units) {
                out.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    out
}

pub(crate) fn fantasy_filter(value: &serde_json::Value) -> Result<HeaderMap, Error> {
    let mut headers = HeaderMap::new();
    let raw = ascii_json(&serde_json::to_string(value).map_err(|_| Error::Request)?);
    let header = HeaderValue::from_str(&raw).map_err(|_| Error::Request)?;
    headers.insert(http_cfg::FANTASY_FILTER_HEADER, header);
    Ok(headers)
}
