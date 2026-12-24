//! Behavior tests. Constructors here are `pub(crate)` and `cfg(test)` only.

use wiremock::matchers::{method, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::client::Client;
use crate::generated::paging;
use crate::http::{Http, Origins};

mod activity;
mod auth;
mod boxscore;
mod cookies;
mod draft;
mod league;
mod mapping;
mod nfl;
mod players;
mod pro;
mod quality;
mod raw;
mod retry;
mod scrubbed;
mod stats;
mod transactions;
mod views;
mod views_more;

impl Client {
    pub(crate) fn test(league_id: u32, origins: Origins) -> Self {
        Self {
            http: test_http(origins),
            league_id: Some(league_id),
            cookies: None,
            scoring: crate::Scoring::Ppr,
            page_limit: paging::PAGE_LIMIT,
            max_pages: paging::MAX_PAGES,
            sent: None,
        }
    }

    pub(crate) fn test_public(origins: Origins) -> Self {
        Self {
            http: test_http(origins),
            league_id: None,
            cookies: None,
            scoring: crate::Scoring::Ppr,
            page_limit: paging::PAGE_LIMIT,
            max_pages: paging::MAX_PAGES,
            sent: None,
        }
    }

    pub(crate) fn with_page_limits(mut self, page_limit: u32, max_pages: u32) -> Self {
        self.page_limit = page_limit;
        self.max_pages = max_pages;
        self
    }
}

fn test_http(origins: Origins) -> Http {
    Http::with_timings(
        origins,
        paging::TEST_TIMEOUT,
        paging::TEST_TIMEOUT,
        std::time::Duration::from_millis(1),
    )
    .expect("test http")
}

pub(crate) fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("missing fixture {name}: {e}"))
}

pub(crate) struct Servers {
    pub fantasy: MockServer,
    pub communication: MockServer,
    pub site: MockServer,
}

impl Servers {
    pub async fn start() -> Self {
        Self {
            fantasy: MockServer::start().await,
            communication: MockServer::start().await,
            site: MockServer::start().await,
        }
    }

    fn origins(&self) -> Origins {
        Origins::parse(
            &self.fantasy.uri(),
            &self.communication.uri(),
            &self.site.uri(),
        )
        .expect("mock uri")
    }

    pub fn client(&self, league_id: u32) -> Client {
        Client::test(league_id, self.origins())
    }

    pub fn public(&self) -> Client {
        Client::test_public(self.origins())
    }
}

pub(crate) fn json_ok(body: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(body.to_owned(), "application/json")
}

pub(crate) async fn mount_league(server: &MockServer, body: &str) {
    Mock::given(method("GET"))
        .and(path_regex(
            r"^/apis/v3/games/ffl/seasons/\d+/segments/0/leagues/\d+$",
        ))
        .respond_with(json_ok(body))
        .mount(server)
        .await;
}
