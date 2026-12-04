use reqwest::header::{HeaderMap, HeaderValue, COOKIE};
use reqwest::{Client as ReqwestClient, Method, Url};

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

#[derive(Clone, Debug)]
pub(crate) struct Http {
    pub(crate) client: ReqwestClient,
    pub(crate) origins: Origins,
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
        Self::with_timeouts(
            Origins::production()?,
            http_cfg::REQUEST_TIMEOUT,
            http_cfg::CONNECT_TIMEOUT,
        )
    }

    pub(crate) fn with_timeouts(
        origins: Origins,
        request: std::time::Duration,
        connect: std::time::Duration,
    ) -> Result<Self, Error> {
        let client = ReqwestClient::builder()
            .user_agent(http_cfg::USER_AGENT)
            .timeout(request)
            .connect_timeout(connect)
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()
            .map_err(|_| Error::Request)?;
        Ok(Self { client, origins })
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
    pub(crate) async fn get(
        &self,
        url: Url,
        cookies: Option<&Cookies>,
        extra_headers: Option<HeaderMap>,
    ) -> Result<GetBody, Error> {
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
            return Err(Error::Redirect);
        }
        if !status.is_success() {
            return Err(Error::from_status(
                status.as_u16(),
                cookies_sent,
                fantasy_origin,
            ));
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

fn join(origin: &Url, path: &str) -> Result<Url, Error> {
    origin.join(path).map_err(|_| Error::Request)
}

pub(crate) fn fantasy_filter(value: &serde_json::Value) -> Result<HeaderMap, Error> {
    let mut headers = HeaderMap::new();
    let raw = serde_json::to_string(value).map_err(|_| Error::Request)?;
    let header = HeaderValue::from_str(&raw).map_err(|_| Error::Request)?;
    headers.insert(http_cfg::FANTASY_FILTER_HEADER, header);
    Ok(headers)
}
