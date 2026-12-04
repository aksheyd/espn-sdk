use crate::error::Error;
use crate::models::NflOdds;
use crate::tests::{fixture, json_ok, Servers};
use crate::NflScoreboardParams;
use time::UtcOffset;
use wiremock::matchers::{method, path, query_param};
use wiremock::Mock;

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
    assert!(home.score.is_finite());
    match g.odds {
        NflOdds::Market { spread, .. } => assert!(spread.is_finite()),
        NflOdds::Absent => panic!("fixture has pickcenter odds"),
    }
}
