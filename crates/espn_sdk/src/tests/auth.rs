use crate::error::{AuthReason, Error};
use crate::tests::{fixture, json_ok, Servers};
use crate::{Client, LeagueParams, NflScoreboardParams};
use wiremock::matchers::{header_exists, method, path, path_regex, query_param};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn unauthorized_without_cookies_is_not_league_not_visible() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456$"))
        .respond_with(
            ResponseTemplate::new(401).set_body_raw(fixture("error_401.json"), "application/json"),
        )
        .mount(&servers.fantasy)
        .await;
    // History fallback also 401.
    Mock::given(method("GET"))
        .and(path_regex(r"/leagueHistory/123456$"))
        .respond_with(
            ResponseTemplate::new(401).set_body_raw(fixture("error_401.json"), "application/json"),
        )
        .mount(&servers.fantasy)
        .await;

    let err = client.league(LeagueParams::new(2025)).await.unwrap_err();
    match err {
        Error::Unauthorized {
            reason: AuthReason::CookiesNotSent,
        } => {}
        other => panic!("expected Unauthorized CookiesNotSent, got {other:?}"),
    }
    let msg = err.to_string();
    assert!(msg.contains("were not sent"));
    assert!(!msg.to_lowercase().contains("client has no cookies"));
}

#[tokio::test]
async fn fantasy_401_with_cookies_sent_is_league_not_visible() {
    let servers = Servers::start().await;
    let mut client = servers.client(123456);
    client.set_cookies("s2", "{id}").unwrap();
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456$"))
        .and(header_exists("Cookie"))
        .respond_with(
            ResponseTemplate::new(401).set_body_raw(fixture("error_401.json"), "application/json"),
        )
        .mount(&servers.fantasy)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"/leagueHistory/123456$"))
        .respond_with(
            ResponseTemplate::new(401).set_body_raw(fixture("error_401.json"), "application/json"),
        )
        .mount(&servers.fantasy)
        .await;

    let err = client.league(LeagueParams::new(2025)).await.unwrap_err();
    assert!(matches!(err, Error::LeagueNotVisible));
}

#[tokio::test]
async fn site_api_401_with_stored_cookies_is_not_league_not_visible() {
    let servers = Servers::start().await;
    let mut client = servers.public();
    client.set_cookies("s2", "{id}").unwrap();
    assert!(client.has_cookies());
    Mock::given(method("GET"))
        .and(path("/apis/fantasy/v2/games/ffl/games"))
        .respond_with(
            ResponseTemplate::new(401).set_body_raw(fixture("error_401.json"), "application/json"),
        )
        .mount(&servers.site)
        .await;

    let err = client
        .nfl_scoreboard(NflScoreboardParams::new(20251130, 20251130).unwrap())
        .await
        .unwrap_err();
    match err {
        Error::Unauthorized {
            reason: AuthReason::CookiesNotSent,
        } => {}
        Error::LeagueNotVisible => panic!("site.api 401 must not be LeagueNotVisible"),
        other => panic!("unexpected {other:?}"),
    }
}

#[tokio::test]
async fn only_401_falls_back_to_the_other_url() {
    let servers = Servers::start().await;
    let client = servers.client(123456);

    Mock::given(method("GET"))
        .and(path_regex(r"/seasons/2025/segments/0/leagues/123456$"))
        .respond_with(
            ResponseTemplate::new(401).set_body_raw(fixture("error_401.json"), "application/json"),
        )
        .expect(2)
        .mount(&servers.fantasy)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"/leagueHistory/123456$"))
        .and(query_param("seasonId", "2025"))
        .respond_with(json_ok(&fixture("history_2017.json")))
        .expect(2)
        .mount(&servers.fantasy)
        .await;

    let league = client.league(LeagueParams::new(2025)).await.unwrap();
    assert_eq!(league.season, 2017);
    // Winner is not stored: a second call hits modern first again.
    let again = client.league(LeagueParams::new(2025)).await.unwrap();
    assert_eq!(again.season, 2017);
}

#[tokio::test]
async fn history_unwraps_array_zero() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    // 2017 starts on history.
    Mock::given(method("GET"))
        .and(path_regex(r"/leagueHistory/123456$"))
        .respond_with(json_ok(&fixture("history_2017.json")))
        .expect(1)
        .mount(&servers.fantasy)
        .await;

    let league = client.league(LeagueParams::new(2017)).await.unwrap();
    assert_eq!(league.season, 2017);
    assert_eq!(league.size, 8);
}

#[tokio::test]
async fn status_404_does_not_retry() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456$"))
        .respond_with(
            ResponseTemplate::new(404).set_body_raw(fixture("error_404.json"), "application/json"),
        )
        .expect(1)
        .mount(&servers.fantasy)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"/leagueHistory/"))
        .respond_with(json_ok(&fixture("history_2017.json")))
        .expect(0)
        .mount(&servers.fantasy)
        .await;

    let err = client.league(LeagueParams::new(2025)).await.unwrap_err();
    assert!(matches!(err, Error::NotFound));
}

#[tokio::test]
async fn status_403_429_500_do_not_retry() {
    for (code, check) in [
        (
            403u16,
            (|e: &Error| matches!(e, Error::Forbidden)) as fn(&Error) -> bool,
        ),
        (429, |e| {
            matches!(e, Error::RateLimited { retry_after: None })
        }),
        (500, |e| matches!(e, Error::Status { status: 500 })),
    ] {
        let servers = Servers::start().await;
        let client = servers.client(1);
        Mock::given(method("GET"))
            .and(path_regex(r"/leagues/1$"))
            .respond_with(ResponseTemplate::new(code).set_body_string("{}"))
            .expect(1)
            .mount(&servers.fantasy)
            .await;
        Mock::given(method("GET"))
            .and(path_regex(r"/leagueHistory/"))
            .respond_with(json_ok("{}"))
            .expect(0)
            .mount(&servers.fantasy)
            .await;
        let err = client.league(LeagueParams::new(2025)).await.unwrap_err();
        assert!(check(&err), "status {code} -> {err:?}");
    }
}

#[tokio::test]
async fn public_client_league_needs_id() {
    let err = Client::public()
        .unwrap()
        .league(LeagueParams::new(2025))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::MissingLeagueId));
}

#[tokio::test]
async fn decode_error_does_not_dump_body() {
    let servers = Servers::start().await;
    let client = servers.client(1);
    let secret_body = r#"{"settings":"this-unique-body-must-not-appear","id":1}"#;
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/1$"))
        .respond_with(json_ok(secret_body))
        .mount(&servers.fantasy)
        .await;
    let err = client.league(LeagueParams::new(2025)).await.unwrap_err();
    let msg = format!("{err:?}{err}");
    assert!(
        !msg.contains("this-unique-body-must-not-appear"),
        "decode error leaked body: {msg}"
    );
}
