use crate::cookies::{cookie_value_ok, Cookies};
use crate::error::Error;
use crate::tests::{fixture, Servers};
use crate::{Client, LeagueParams};

#[test]
fn constructors_and_league_id() {
    let c = Client::new(123456).unwrap();
    assert_eq!(c.league_id(), Some(123456));
    assert!(!c.has_cookies());
    let p = Client::public().unwrap();
    assert_eq!(p.league_id(), None);
}

#[test]
fn cookie_octet_allows_braces_hyphen_percent() {
    assert!(cookie_value_ok("{ABC-123}"));
    assert!(cookie_value_ok("ae%3D%2Fxyz"));
    assert!(!cookie_value_ok("has space"));
    assert!(!cookie_value_ok("has;semicolon"));
    assert!(!cookie_value_ok("has,comma"));
    assert!(!cookie_value_ok("has\"quote"));
    assert!(!cookie_value_ok("has\\slash"));
    assert!(!cookie_value_ok(""));
}

#[test]
fn set_cookies_empty_pair_is_noop() {
    let mut c = Client::new(1).unwrap();
    assert!(!c.has_cookies());
    c.set_cookies("", "").unwrap();
    assert!(!c.has_cookies());
    c.set_cookies("abc", "{DEF}").unwrap();
    assert!(c.has_cookies());
    c.set_cookies("", "").unwrap();
    assert!(c.has_cookies(), "empty pair must not clear");
}

#[test]
fn set_cookies_invalid_leaves_stored() {
    let mut c = Client::new(1).unwrap();
    c.set_cookies("good", "{SWID}").unwrap();
    let err = c.set_cookies("bad value", "{SWID}").unwrap_err();
    assert!(matches!(err, Error::InvalidCookies));
    assert!(c.has_cookies());
}

#[test]
fn with_cookies_is_strict() {
    let err = Client::new(1).unwrap().with_cookies("", "").unwrap_err();
    assert!(matches!(err, Error::InvalidCookies));
    let err = Client::new(1)
        .unwrap()
        .with_cookies("ok", "has space")
        .unwrap_err();
    assert!(matches!(err, Error::InvalidCookies));
    let c = Client::new(1).unwrap().with_cookies("s2", "{id}").unwrap();
    assert!(c.has_cookies());
}

#[test]
fn cookies_debug_does_not_contain_values() {
    let c = Cookies::parse("secret-s2-value", "{SWID-VALUE}").unwrap();
    let d = format!("{c:?}");
    assert!(!d.contains("secret-s2-value"));
    assert!(!d.contains("SWID-VALUE"));
    assert!(!d.contains("espn_s2="));
}

#[test]
fn header_sends_values_as_given() {
    let c = Cookies::parse("ae%2Fraw", "{Aa-Bb}").unwrap();
    assert_eq!(c.header_value(), "espn_s2=ae%2Fraw; SWID={Aa-Bb};");
}

#[tokio::test]
async fn cookies_sent_to_both_fantasy_origins_and_never_site() {
    use wiremock::matchers::{header, header_exists, method, path, path_regex};
    use wiremock::{Mock, ResponseTemplate};

    let servers = Servers::start().await;
    let mut client = servers.client(123456);
    client.set_cookies("s2val", "{SWID}").unwrap();
    let cookie = "espn_s2=s2val; SWID={SWID};";

    Mock::given(method("GET"))
        .and(path_regex(
            r"^/apis/v3/games/ffl/seasons/2025/segments/0/leagues/123456$",
        ))
        .and(header("Cookie", cookie))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(fixture("league_settings.json"), "application/json"),
        )
        .expect(1)
        .mount(&servers.fantasy)
        .await;

    Mock::given(method("GET"))
        .and(path_regex(
            r"^/apis/v3/games/ffl/seasons/2025/segments/0/leagues/123456/communication/$",
        ))
        .and(header("Cookie", cookie))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(fixture("message_board.json"), "application/json"),
        )
        .expect(1)
        .mount(&servers.communication)
        .await;

    Mock::given(method("GET"))
        .and(path("/apis/fantasy/v2/games/ffl/games"))
        .and(header_exists("Cookie"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&servers.site)
        .await;

    Mock::given(method("GET"))
        .and(path("/apis/fantasy/v2/games/ffl/games"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(fixture("nfl_scoreboard.json"), "application/json"),
        )
        .expect(1)
        .mount(&servers.site)
        .await;

    client.league(LeagueParams::new(2025)).await.unwrap();
    client
        .message_board_body(crate::MessageBoardParams::new(2025))
        .await
        .unwrap();
    let board = client
        .nfl_scoreboard(crate::NflScoreboardParams::new(20251130, 20251201).unwrap())
        .await
        .unwrap();
    assert!(!board.games.is_empty());
}

#[tokio::test]
async fn communication_reads_never_hit_the_reads_origin() {
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, ResponseTemplate};

    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(path_regex(r"/communication/$"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&servers.fantasy)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"/communication/$"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(fixture("message_board.json"), "application/json"),
        )
        .expect(1)
        .mount(&servers.communication)
        .await;
    client
        .message_board_body(crate::MessageBoardParams::new(2025))
        .await
        .unwrap();
}
