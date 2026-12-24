use std::time::{Duration, Instant};

use time::format_description::well_known::Rfc2822;
use time::OffsetDateTime;
use wiremock::matchers::{method, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::error::Error;
use crate::http::Origins;
use crate::tests::{fixture, json_ok, mount_league, Servers};
use crate::{Client, LeagueParams};

async fn fail_first(server: &MockServer, times: u64, response: ResponseTemplate) {
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456$"))
        .respond_with(response)
        .up_to_n_times(times)
        .expect(times)
        .mount(server)
        .await;
}

async fn read(client: &Client) -> Result<(), Error> {
    client
        .league_body(LeagueParams::new(2025))
        .await
        .map(|_| ())
}

#[tokio::test]
async fn a_brief_gateway_failure_is_retried() {
    for status in [502, 503, 504] {
        let servers = Servers::start().await;
        fail_first(&servers.fantasy, 2, ResponseTemplate::new(status)).await;
        mount_league(&servers.fantasy, &fixture("league_settings.json")).await;
        read(&servers.client(123456)).await.unwrap();
    }
}

#[tokio::test]
async fn retries_stop_at_the_limit() {
    for (max_retries, requests) in [(0, 1), (2, 3)] {
        let servers = Servers::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(503))
            .expect(requests)
            .mount(&servers.fantasy)
            .await;
        let client = servers.client(123456).with_max_retries(max_retries);
        let err = read(&client).await.unwrap_err();
        assert!(matches!(err, Error::Status { status: 503 }), "{err:?}");
    }
}

#[tokio::test]
async fn rate_limit_waits_as_long_as_espn_asks() {
    let servers = Servers::start().await;
    fail_first(
        &servers.fantasy,
        1,
        ResponseTemplate::new(429).insert_header("retry-after", "1"),
    )
    .await;
    mount_league(&servers.fantasy, &fixture("league_settings.json")).await;
    let started = Instant::now();
    read(&servers.client(123456)).await.unwrap();
    assert!(started.elapsed() >= Duration::from_secs(1));
}

#[tokio::test]
async fn a_long_rate_limit_is_returned_with_its_wait() {
    let date = (OffsetDateTime::now_utc() + time::Duration::hours(1))
        .format(&Rfc2822)
        .unwrap()
        .replace("+0000", "GMT");
    for header in ["3600", date.as_str()] {
        let servers = Servers::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(429).insert_header("retry-after", header))
            .expect(1)
            .mount(&servers.fantasy)
            .await;
        let err = read(&servers.client(123456)).await.unwrap_err();
        let Error::RateLimited {
            retry_after: Some(wait),
        } = err
        else {
            panic!("{header}: {err:?}");
        };
        assert!(
            (3590..=3600).contains(&wait.as_secs()),
            "{header}: {wait:?}"
        );
    }
}

#[tokio::test]
async fn a_timeout_is_not_retried() {
    let servers = Servers::start().await;
    Mock::given(method("GET"))
        .respond_with(json_ok("{}").set_delay(Duration::from_secs(5)))
        .expect(1)
        .mount(&servers.fantasy)
        .await;
    let err = read(&servers.client(123456)).await.unwrap_err();
    assert!(matches!(err, Error::Timeout), "{err:?}");
}

#[tokio::test]
async fn a_proxy_carries_the_request() {
    let proxy = MockServer::start().await;
    mount_league(&proxy, &fixture("league_settings.json")).await;
    let origin = "http://espn.invalid";
    let client = Client::test(123456, Origins::parse(origin, origin, origin).unwrap());
    let direct = read(&client.clone().with_max_retries(0)).await.unwrap_err();
    assert!(matches!(direct, Error::Connect), "{direct:?}");
    read(&client.with_proxy(&proxy.uri()).unwrap())
        .await
        .unwrap();
    let requests = proxy.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
}

#[test]
fn a_bad_proxy_is_an_input_error() {
    for bad in ["", "host:8080", "socks5://host:1080", "http://"] {
        let err = Client::public().unwrap().with_proxy(bad).unwrap_err();
        assert!(matches!(err, Error::InvalidProxy), "{bad}: {err:?}");
    }
}

#[test]
fn a_proxy_password_is_not_shown() {
    let client = Client::public()
        .unwrap()
        .with_proxy("http://user:proxy-secret@host:8080")
        .unwrap();
    assert!(!format!("{client:?}").contains("proxy-secret"));
}

#[tokio::test]
async fn requests_name_this_version() {
    let servers = Servers::start().await;
    let _ = servers.public().game_body().await;
    let sent = servers.fantasy.received_requests().await.unwrap();
    let want = concat!("espn-sdk/", env!("CARGO_PKG_VERSION"));
    assert_eq!(sent[0].headers["user-agent"], want);
}
