use crate::error::Error;
use crate::tests::{fixture, json_ok, Servers};
use crate::{
    FreeAgentsParams, LineupSlot, NflTeam, PlayerCardParams, PlayerFilter, PlayerSort,
    PlayersParams, ProjectionsParams, Scoring,
};
use serde_json::{json, Value};
use wiremock::matchers::{method, query_param};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn players_reads_kona_players_key() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(query_param("view", "kona_player_info"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-fantasy-filter-player-count", "6")
                .set_body_raw(fixture("kona_players.json"), "application/json"),
        )
        .mount(&servers.fantasy)
        .await;
    let players = client.players(PlayersParams::new(2025, 1)).await.unwrap();
    assert_eq!(players.len(), 6);
}

#[tokio::test]
async fn free_agents_uses_kona() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(query_param("view", "kona_player_info"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-fantasy-filter-player-count", "2")
                .set_body_raw(fixture("kona_players.json"), "application/json"),
        )
        .mount(&servers.fantasy)
        .await;
    let players = client
        .free_agents(FreeAgentsParams::new(2025, 1))
        .await
        .unwrap();
    assert!(!players.is_empty());
}

#[tokio::test]
async fn player_card_returns_one_player() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(query_param("view", "kona_playercard"))
        .respond_with(json_ok(&fixture("player_card.json")))
        .mount(&servers.fantasy)
        .await;
    let card = client
        .player_card(PlayerCardParams::new(2025, 3139477, 1))
        .await
        .unwrap();
    assert_eq!(card.player.id, 3139477);
    assert_eq!(card.player.full_name.as_str(), "Patrick Mahomes");
}

#[tokio::test]
async fn projections_take_applied_total_for_the_period() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(query_param("view", "kona_player_info"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-fantasy-filter-player-count", "6")
                .set_body_raw(fixture("kona_players.json"), "application/json"),
        )
        .mount(&servers.fantasy)
        .await;
    let projs = client
        .projections(ProjectionsParams::new(2025, 1))
        .await
        .unwrap();
    assert!(
        projs
            .iter()
            .any(|p| p.scoring_period == 1 && p.applied_total.is_some_and(|n| n > 0.0)),
        "expected at least one week-1 projection"
    );
}

#[tokio::test]
async fn pagination_cap_errors_instead_of_truncating() {
    let servers = Servers::start().await;
    let client = servers.client(123456).with_page_limits(2, 2);
    // Two pages of two, with ESPN reporting more, must error rather than
    // silently truncate.
    let body = fixture("kona_players.json");
    Mock::given(method("GET"))
        .and(query_param("view", "kona_player_info"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-fantasy-filter-player-count", "50")
                .set_body_raw(body, "application/json"),
        )
        .expect(2)
        .mount(&servers.fantasy)
        .await;
    let err = client
        .players(PlayersParams::new(2025, 1))
        .await
        .unwrap_err();
    let msg = err.to_string();
    match err {
        Error::PageCap {
            pages,
            fetched,
            total,
        } => {
            assert_eq!(pages, 2);
            assert!(fetched > 0);
            assert_eq!(total, Some(50));
            assert!(
                msg.contains("ESPN reports at least 50"),
                "display should cite ESPN's count header: {msg}"
            );
        }
        other => panic!("expected PageCap, got {other:?}"),
    }
}

#[tokio::test]
async fn pagination_cap_without_count_header_is_not_complete() {
    let servers = Servers::start().await;
    let client = servers.client(123456).with_page_limits(2, 2);
    let body = fixture("kona_players.json");
    Mock::given(method("GET"))
        .and(query_param("view", "kona_player_info"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(body, "application/json"))
        .expect(2)
        .mount(&servers.fantasy)
        .await;
    let err = client
        .players(PlayersParams::new(2025, 1))
        .await
        .unwrap_err();
    let msg = err.to_string();
    match err {
        Error::PageCap {
            pages,
            fetched,
            total,
        } => {
            assert_eq!(pages, 2);
            assert!(fetched > 0);
            assert_eq!(total, None, "missing header is not an invented ESPN total");
            assert!(
                !msg.contains("ESPN reports"),
                "display must not claim ESPN reported a count: {msg}"
            );
            assert!(
                msg.contains("ESPN did not report a player count"),
                "display should say the count was absent: {msg}"
            );
        }
        other => panic!("expected PageCap, got {other:?}"),
    }
}

async fn sent_filters(servers: &Servers) -> Vec<Value> {
    let requests = servers.fantasy.received_requests().await.unwrap();
    requests
        .iter()
        .map(|r| {
            let text = r.headers.get("x-fantasy-filter").unwrap();
            let filter: Value = serde_json::from_str(text.to_str().unwrap()).unwrap();
            filter["players"].clone()
        })
        .collect()
}

async fn mount_players(servers: &Servers, body: String, count: &str) {
    Mock::given(method("GET"))
        .and(query_param("view", "kona_player_info"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-fantasy-filter-player-count", count)
                .set_body_raw(body, "application/json"),
        )
        .mount(&servers.fantasy)
        .await;
}

#[tokio::test]
async fn no_filter_sends_what_it_always_sent() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    mount_players(&servers, fixture("kona_players.json"), "6").await;
    let params = PlayersParams::new(2025, 1);
    client.players_body(params.clone(), 500).await.unwrap();
    client.free_agents_body(params.clone(), 0).await.unwrap();
    client.projections_body(params, 0).await.unwrap();
    let owned = json!({"sortPriority": 1, "sortAsc": false});
    assert_eq!(
        sent_filters(&servers).await,
        [
            json!({"limit": 500, "offset": 500, "sortPercOwned": owned}),
            json!({
                "limit": 500, "offset": 0, "sortPercOwned": owned,
                "filterStatus": {"value": ["FREEAGENT", "WAIVERS"]},
            }),
            json!({
                "limit": 500, "offset": 0, "sortPercOwned": owned,
                "filterStatus": {"value": ["FREEAGENT", "WAIVERS", "ONTEAM"]},
                "filterSlotIds": {"value": [0, 2, 4, 6, 16, 17]},
            }),
        ]
    );
}

#[tokio::test]
async fn a_filter_is_sent_to_espn() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    mount_players(&servers, fixture("kona_players.json"), "6").await;
    let filter = PlayerFilter::new()
        .positions([LineupSlot::RunningBack])
        .nfl_teams([NflTeam::Kc])
        .ids([15847])
        .name("smith")
        .limit(3);
    client
        .free_agents_body(FreeAgentsParams::new(2025, 1).filter(filter.clone()), 3)
        .await
        .unwrap();
    client
        .projections_body(ProjectionsParams::new(2025, 1).filter(filter), 0)
        .await
        .unwrap();
    let sent = sent_filters(&servers).await;
    let shared = json!({
        "limit": 3,
        "sortPercOwned": {"sortPriority": 1, "sortAsc": false},
        "filterSlotIds": {"value": [2]},
        "filterProTeamIds": {"value": [12]},
        "filterIds": {"value": [15847]},
        "filterName": {"value": "smith"},
    });
    for (key, value) in shared.as_object().unwrap() {
        assert_eq!(&sent[0][key], value);
        assert_eq!(&sent[1][key], value);
    }
    assert_eq!(sent[0]["offset"], 3);
    assert_eq!(sent[0]["filterStatus"]["value"][0], "FREEAGENT");
}

#[tokio::test]
async fn each_sort_replaces_the_default_one() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    mount_players(&servers, fixture("kona_players.json"), "6").await;
    let sorts = [
        ("owned", "sortPercOwned", Value::Null),
        ("started", "sortPercStarted", Value::Null),
        ("trending", "sortPercChanged", Value::Null),
        ("season_points", "sortAppliedStatTotal", json!("002025")),
        (
            "week_points",
            "sortAppliedStatTotalForScoringPeriodId",
            json!(9),
        ),
        ("week_projection", "sortAppliedStatTotal", json!("1120259")),
    ];
    for (name, _, _) in &sorts {
        let filter = PlayerFilter::new().sort_name(name).unwrap();
        client
            .players_body(PlayersParams::new(2025, 9).filter(filter), 0)
            .await
            .unwrap();
    }
    for (sent, (_, key, value)) in sent_filters(&servers).await.iter().zip(&sorts) {
        let used: Vec<&String> = sent
            .as_object()
            .unwrap()
            .keys()
            .filter(|k| k.starts_with("sort"))
            .collect();
        assert_eq!(used, [key]);
        assert_eq!(sent[*key]["sortAsc"], false);
        assert_eq!(&sent[*key]["value"], value);
    }
}

#[tokio::test]
async fn a_limit_stops_the_joined_read() {
    let servers = Servers::start().await;
    let client = servers.client(123456).with_page_limits(6, 20);
    mount_players(&servers, fixture("kona_players.json"), "1000").await;
    let params = PlayersParams::new(2025, 1).filter(PlayerFilter::new().limit(12));
    let players = client.players(params).await.unwrap();
    assert_eq!(players.len(), 12);
    let pages: Vec<(Value, Value)> = sent_filters(&servers)
        .await
        .into_iter()
        .map(|f| (f["limit"].clone(), f["offset"].clone()))
        .collect();
    assert_eq!(pages, [(json!(6), json!(0)), (json!(6), json!(6))]);
}

#[tokio::test]
async fn a_skipped_row_does_not_end_the_joined_read() {
    let servers = Servers::start().await;
    let client = servers.client(123456).with_page_limits(6, 20);
    let mut body: Value = serde_json::from_str(&fixture("kona_players.json")).unwrap();
    body["players"][0] = json!({});
    mount_players(&servers, body.to_string(), "12").await;
    let players = client.players(PlayersParams::new(2025, 1)).await.unwrap();
    assert_eq!(players.len(), 10, "two pages, each with one broken row");
}

#[tokio::test]
async fn a_bad_filter_fails_before_any_request() {
    let bad = |filter: Result<PlayerFilter, Error>| {
        assert!(matches!(filter, Err(Error::InvalidPlayerFilter)));
    };
    bad(PlayerFilter::new().position_names(&["RB", "rb"]));
    bad(PlayerFilter::new().position_names(&["Unknown(0)"]));
    bad(PlayerFilter::new().nfl_team_names(&["XYZ"]));
    bad(PlayerFilter::new().sort_name("best"));
    let named = PlayerFilter::new()
        .position_names(&["D/ST", "FLEX"])
        .unwrap()
        .nfl_team_names(&["WSH"])
        .unwrap()
        .sort_name("trending")
        .unwrap();
    let typed = PlayerFilter::new()
        .positions([LineupSlot::DefenseSpecialTeams, LineupSlot::Flex])
        .nfl_teams([NflTeam::Wsh])
        .sort(PlayerSort::Trending);
    assert_eq!(named, typed);

    let servers = Servers::start().await;
    let none = PlayersParams::new(2025, 1).filter(PlayerFilter::new().limit(0));
    let err = servers.client(1).players(none).await.unwrap_err();
    assert!(matches!(err, Error::InvalidPlayerFilter));
    assert!(sent_filters(&servers).await.is_empty());
}

#[tokio::test]
async fn a_client_with_no_league_reads_players_under_default_scoring() {
    let servers = Servers::start().await;
    mount_players(&servers, fixture("kona_players.json"), "6").await;
    Mock::given(method("GET"))
        .and(query_param("view", "kona_playercard"))
        .respond_with(json_ok(&fixture("player_card.json")))
        .mount(&servers.fantasy)
        .await;
    let ppr = servers.public();
    let standard = servers.public().with_scoring(Scoring::Standard);
    let week = PlayersParams::new(2025, 1);
    ppr.players(week.clone()).await.unwrap();
    standard.players_body(week.clone(), 0).await.unwrap();
    ppr.projections(week.clone()).await.unwrap();
    let card = PlayerCardParams::new(2025, 3139477, 1);
    standard.player_card(card).await.unwrap();
    let league = servers.client(123456).with_scoring(Scoring::Standard);
    league.players(week.clone()).await.unwrap();

    let paths: Vec<String> = servers
        .fantasy
        .received_requests()
        .await
        .unwrap()
        .iter()
        .map(|r| {
            let (_, tail) = r.url.path().split_once("/segments/0/").unwrap();
            tail.to_owned()
        })
        .collect();
    assert_eq!(
        paths,
        [
            "leaguedefaults/3",
            "leaguedefaults/1",
            "leaguedefaults/3",
            "leaguedefaults/1",
            "leagues/123456"
        ]
    );

    let missing = |err| assert!(matches!(err, Error::MissingLeagueId));
    missing(ppr.free_agents(week.clone()).await.unwrap_err());
    missing(ppr.free_agents_body(week, 0).await.unwrap_err());
    assert!(matches!(
        ppr.with_scoring_name("half"),
        Err(Error::InvalidScoring)
    ));
}

#[tokio::test]
async fn a_card_for_an_unknown_player_is_not_a_decode_error() {
    let servers = Servers::start().await;
    for (body, code) in [(r#"{"players": []}"#, "PLAYER_NOT_FOUND"), ("{}", "DECODE")] {
        servers.fantasy.reset().await;
        Mock::given(method("GET"))
            .respond_with(json_ok(body))
            .mount(&servers.fantasy)
            .await;
        let err = servers
            .public()
            .player_card(PlayerCardParams::new(2025, 1, 1))
            .await
            .unwrap_err();
        assert_eq!(err.code(), code);
    }
}
