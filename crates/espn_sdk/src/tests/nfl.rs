use crate::error::Error;
use crate::models::NflOdds;
use crate::tests::{fixture, json_ok, Servers};
use crate::NflScoreboardParams;
use time::UtcOffset;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

#[test]
fn date_window_validated_before_http() {
    assert!(NflScoreboardParams::new(20251130, 20251201).is_ok());
    assert!(matches!(
        NflScoreboardParams::new(20251301, 20251301),
        Err(Error::InvalidDateWindow)
    ));
    assert!(matches!(
        NflScoreboardParams::new(20251201, 20251130),
        Err(Error::InvalidDateWindow)
    ));
    assert!(matches!(
        NflScoreboardParams::new(2025, 2025),
        Err(Error::InvalidDateWindow)
    ));
}

#[tokio::test]
async fn invalid_window_does_not_hit_the_network() {
    let servers = Servers::start().await;
    let client = servers.public();
    Mock::given(method("GET"))
        .respond_with(json_ok("{}"))
        .expect(0)
        .mount(&servers.site)
        .await;
    let params = NflScoreboardParams {
        start: 20250230,
        end: 20250230,
    };
    let err = client.nfl_scoreboard(params).await.unwrap_err();
    assert!(matches!(err, Error::InvalidDateWindow));
}

#[tokio::test]
async fn nfl_scoreboard_maps_scores_odds_and_utc() {
    let servers = Servers::start().await;
    let client = servers.public();
    Mock::given(method("GET"))
        .and(path("/apis/fantasy/v2/games/ffl/games"))
        .and(query_param("dates", "20251130-20251201"))
        .respond_with(json_ok(&fixture("nfl_scoreboard.json")))
        .mount(&servers.site)
        .await;
    let board = client
        .nfl_scoreboard(NflScoreboardParams::new(20251130, 20251201).unwrap())
        .await
        .unwrap();
    assert_eq!(board.games.len(), 3);
    let g = &board.games[0];
    assert_eq!(g.start.offset(), UtcOffset::UTC);
    let home = g.home.as_ref().unwrap();
    assert!(home.score.unwrap().is_finite());
    match g.odds {
        NflOdds::Market { spread, .. } => assert!(spread.is_finite()),
        NflOdds::Absent => panic!("fixture has pickcenter odds"),
    }
}

#[tokio::test]
async fn an_upcoming_game_has_no_score() {
    let servers = Servers::start().await;
    let mut body: serde_json::Value =
        serde_json::from_str(&fixture("nfl_scoreboard.json")).unwrap();
    for side in body["events"][0]["competitors"].as_array_mut().unwrap() {
        side["score"] = "".into();
    }
    Mock::given(method("GET"))
        .respond_with(json_ok(&body.to_string()))
        .mount(&servers.site)
        .await;
    let params = NflScoreboardParams::new(20251130, 20251201).unwrap();
    let board = servers.public().nfl_scoreboard(params).await.unwrap();
    let game = &board.games[0];
    assert_eq!(game.home.as_ref().unwrap().score, None);
    assert_eq!(game.away.as_ref().unwrap().score, None);
}

#[tokio::test]
async fn a_long_window_is_read_in_parts_and_joined_once() {
    let servers = Servers::start().await;
    let fixture = fixture("nfl_scoreboard.json");
    for dates in [
        "20250901-20250907",
        "20250908-20250914",
        "20250915-20250917",
    ] {
        let mut body: serde_json::Value = serde_json::from_str(&fixture).unwrap();
        body["events"][0]["id"] = dates.into();
        Mock::given(method("GET"))
            .and(query_param("dates", dates))
            .respond_with(json_ok(&body.to_string()))
            .expect(1)
            .mount(&servers.site)
            .await;
    }
    let params = NflScoreboardParams::new(20250901, 20250917).unwrap();
    let board = servers.public().nfl_scoreboard(params).await.unwrap();
    assert_eq!((board.start, board.end), (20250901, 20250917));
    let ids: Vec<&str> = board.games.iter().map(|g| g.id.as_str()).collect();
    assert_eq!(ids.len(), 5);
    assert_eq!(ids[0], "20250901-20250907");
    assert_eq!(ids[3], "20250908-20250914");
    assert_eq!(ids[4], "20250915-20250917");
}

#[test]
fn a_window_over_a_year_is_refused() {
    let year = NflScoreboardParams::new(20240101, 20241231).unwrap();
    assert_eq!(year.windows().unwrap().len(), 53);
    let longer = NflScoreboardParams::new(20240101, 20250101).unwrap();
    assert!(matches!(longer.windows(), Err(Error::InvalidDateWindow)));
}

#[tokio::test]
async fn unreadable_odds_do_not_drop_the_game() {
    let servers = Servers::start().await;
    let mut body: serde_json::Value =
        serde_json::from_str(&fixture("nfl_scoreboard.json")).unwrap();
    body["events"][0]["pickcenter"][0]["homeTeamOdds"]["moneyLine"] = "EVEN".into();
    body["events"][1]["pickcenter"][0]["spread"] = "none".into();
    Mock::given(method("GET"))
        .respond_with(json_ok(&body.to_string()))
        .mount(&servers.site)
        .await;
    let params = NflScoreboardParams::new(20251130, 20251201).unwrap();
    let board = servers.public().nfl_scoreboard(params).await.unwrap();
    assert_eq!(board.games.len(), 3);
    assert!(matches!(
        board.games[0].odds,
        NflOdds::Market {
            home_moneyline: None,
            ..
        }
    ));
}

#[tokio::test]
async fn a_part_espn_fails_is_read_as_halves() {
    let servers = Servers::start().await;
    for (dates, status) in [
        ("20250901-20250903", 500),
        ("20250901-20250902", 504),
        ("20250901-20250901", 200),
        ("20250902-20250902", 200),
        ("20250903-20250903", 200),
    ] {
        let body = serde_json::json!({"events": [{"id": dates, "date": "2025-09-01T17:00Z"}]});
        Mock::given(method("GET"))
            .and(query_param("dates", dates))
            .respond_with(ResponseTemplate::new(status).set_body_json(body))
            .mount(&servers.site)
            .await;
    }
    let client = servers.public().with_max_retries(0);
    let params = NflScoreboardParams::new(20250901, 20250903).unwrap();
    let board = client.nfl_scoreboard(params).await.unwrap();
    let ids: Vec<&str> = board.games.iter().map(|g| g.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "20250901-20250901",
            "20250902-20250902",
            "20250903-20250903"
        ]
    );
}

#[tokio::test]
async fn a_day_espn_fails_is_an_error() {
    let servers = Servers::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&servers.site)
        .await;
    let client = servers.public().with_max_retries(0);
    let params = NflScoreboardParams::new(20250901, 20250903).unwrap();
    let err = client.nfl_scoreboard(params).await.unwrap_err();
    assert!(matches!(err, Error::Status { status: 500, .. }));
}
