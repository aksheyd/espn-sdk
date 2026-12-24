use serde_json::{json, Value};
use wiremock::matchers::{method, path};
use wiremock::Mock;

use crate::error::Error;
use crate::payload;
use crate::tests::views::{kept, mount_view, with_unknown};
use crate::tests::{fixture, json_ok, Servers};
use crate::{GameStateParams, HistoryBody, SeasonParams, SeasonWeek};

#[tokio::test]
async fn history_standings_body_stays_an_array_of_seasons() {
    let s = Servers::start().await;
    mount_view(
        &s.fantasy,
        "/apis/v3/games/ffl/leagueHistory/123456",
        "kona_history_standings",
        None,
        with_unknown("history_standings.json"),
    )
    .await;
    let seasons = s.client(123456).history_standings_body().await.unwrap();
    assert_eq!(seasons.len(), 2);
    assert!(seasons[0].season_id.is_some());
    assert!(seasons[0].teams[0].record.is_some());
    assert!(kept(&seasons[0].extras));
}

#[tokio::test]
async fn game_state_body_is_public_and_reads_the_current_period() {
    let s = Servers::start().await;
    mount_view(
        &s.fantasy,
        "/apis/v3/games/ffl/seasons/2026",
        "kona_game_state",
        None,
        with_unknown("game_state.json"),
    )
    .await;
    let state = s
        .public()
        .game_state_body(GameStateParams::new(2026))
        .await
        .unwrap();
    assert!(state.current_scoring_period.as_ref().unwrap().id.is_some());
    assert!(!state.settings.as_ref().unwrap().client_flags.is_empty());
    assert!(kept(&state.extras));
}

#[tokio::test]
async fn current_week_reads_the_game_with_no_season() {
    let s = Servers::start().await;
    Mock::given(method("GET"))
        .and(path("/apis/v3/games/ffl"))
        .respond_with(json_ok(&with_unknown("game.json")))
        .expect(2)
        .mount(&s.fantasy)
        .await;
    let game = s.public().game_body().await.unwrap();
    assert!(kept(&game.extras));
    assert_eq!(
        s.public().current_week().await.unwrap(),
        SeasonWeek::new(2026, 16)
    );
}

#[tokio::test]
async fn players_wl_body_sends_the_active_filter() {
    let s = Servers::start().await;
    mount_view(
        &s.fantasy,
        "/apis/v3/games/ffl/seasons/2026/players",
        "players_wl",
        Some(json!({"filterActive": {"value": true}})),
        with_unknown("players_wl.json"),
    )
    .await;
    let players = s
        .public()
        .players_wl_body(SeasonParams::new(2026))
        .await
        .unwrap();
    assert!(!players.is_empty());
    assert!(players[0].id.is_some());
    assert!(kept(&players[0].extras));
}

#[tokio::test]
async fn communication_index_body_uses_the_communication_host() {
    let s = Servers::start().await;
    let page = json!({
        "limit": 25,
        "limitPerMessageSet": {"value": 25},
        "offset": 0,
        "sortMessageDate": {"sortPriority": 1, "sortAsc": false}
    });
    let filter = json!({
        "topics": page,
        "topicsByType": {"MSG_BOARD": page, "NOTE": page, "POLL": page}
    });
    mount_view(
        &s.communication,
        "/apis/v3/games/ffl/seasons/2026/segments/0/leagues/123456/communication/",
        "kona_communication_league_index",
        Some(filter),
        with_unknown("communication_index.json"),
    )
    .await;
    let body = s
        .client(123456)
        .communication_index_body(SeasonParams::new(2026))
        .await
        .unwrap();
    let HistoryBody::One(body) = body else {
        panic!("modern communication body must stay one object");
    };
    let topics = body.topics.as_ref().unwrap();
    assert!(topics[0].total_message_count.is_some());
    assert!(body
        .topics_by_type
        .as_ref()
        .unwrap()
        .contains_key("MSG_BOARD"));
    assert!(kept(&body.extras));
}

#[tokio::test]
async fn history_standings_body_rejects_an_empty_array() {
    use wiremock::matchers::{method, path};
    use wiremock::Mock;

    let s = Servers::start().await;
    Mock::given(method("GET"))
        .and(path("/apis/v3/games/ffl/leagueHistory/123456"))
        .respond_with(json_ok("[]"))
        .mount(&s.fantasy)
        .await;
    let err = s.client(123456).history_standings_body().await.unwrap_err();
    assert!(matches!(err, Error::Decode(_)));
}

fn decodes<T: serde::de::DeserializeOwned>(v: &Value) -> Result<(), Error> {
    crate::de::from_value::<T>(v, "case").map(|_| ())
}

#[test]
fn flipping_a_typed_field_in_each_new_fixture_is_decode() {
    type Check = fn(&Value) -> Result<(), Error>;
    let cases: [(&str, &str, Check); 12] = [
        (
            "matchup.json",
            "/schedule/0/away/gamesPlayed",
            decodes::<payload::League>,
        ),
        (
            "current_scoreboard.json",
            "/schedule/0/home/winProbability",
            decodes::<payload::League>,
        ),
        (
            "standings.json",
            "/teams/0/currentSimulationResults",
            decodes::<payload::League>,
        ),
        (
            "live_scoring.json",
            "/status/requestedMatchupPeriodId",
            decodes::<payload::League>,
        ),
        (
            "pending_transactions.json",
            "/pendingTransactions/0/subOrder",
            decodes::<payload::League>,
        ),
        (
            "positional_ratings.json",
            "/positionAgainstOpponent/positionalRatings",
            decodes::<payload::League>,
        ),
        (
            "current_scoreboard.json",
            "/schedule/0/home/totalProjectedPoints",
            decodes::<payload::League>,
        ),
        (
            "history_standings.json",
            "/0/teams",
            decodes::<Vec<payload::League>>,
        ),
        (
            "game.json",
            "/currentSeason/currentScoringPeriod/id",
            decodes::<payload::Game>,
        ),
        (
            "game_state.json",
            "/currentScoringPeriod",
            decodes::<payload::GameState>,
        ),
        ("players_wl.json", "/0/id", decodes::<payload::PlayersWl>),
        (
            "communication_index.json",
            "/topics/0/totalMessageCount",
            decodes::<payload::CommunicationBody>,
        ),
    ];
    for (name, pointer, check) in cases {
        let mut body: Value = serde_json::from_str(&fixture(name)).unwrap();
        check(&body).unwrap_or_else(|e| panic!("{name} must decode before the flip: {e}"));
        let slot = body
            .pointer_mut(pointer)
            .unwrap_or_else(|| panic!("{name} has no {pointer}"));
        *slot = json!("flipped");
        let err = check(&body).expect_err(name);
        let Error::Decode(err) = err else {
            panic!("{name} {pointer}: {err:?}");
        };
        let mut field = String::new();
        for part in pointer.split('/').skip(1) {
            if part.parse::<usize>().is_ok() {
                field.push_str(&format!("[{part}]"));
            } else {
                if !field.is_empty() {
                    field.push('.');
                }
                field.push_str(part);
            }
        }
        assert_eq!(err.field(), Some(field.as_str()), "{name}");
        assert_eq!(
            err.to_string(),
            format!("case: unexpected string at {field}")
        );
    }
}

#[test]
fn decode_error_hides_keys_that_are_data() {
    type ByMember = std::collections::BTreeMap<String, payload::Team>;
    let body = json!({"{0F0F-1234}": {"id": "secret-value"}});
    let err = crate::de::from_value::<ByMember>(&body, "case").unwrap_err();
    assert_eq!(
        err.to_string(),
        "ESPN response could not be decoded: case: unexpected string at *.id"
    );
}

#[test]
fn a_number_error_does_not_quote_the_value() {
    let bad = json!("secret-value");
    for message in [
        crate::de::value_i64(&bad).unwrap_err(),
        crate::de::value_f64(&bad).unwrap_err(),
    ] {
        assert!(!message.contains("secret-value"));
    }
}

#[test]
fn a_filter_header_escapes_accents() {
    let headers = crate::http::fantasy_filter(&json!({"name": "Piñeiro 🏈"})).unwrap();
    let sent = headers.values().next().unwrap().to_str().unwrap();
    assert_eq!(sent, r#"{"name":"Pi\u00f1eiro \ud83c\udfc8"}"#);
    let back: Value = serde_json::from_str(sent).unwrap();
    assert_eq!(back, json!({"name": "Piñeiro 🏈"}));
}
