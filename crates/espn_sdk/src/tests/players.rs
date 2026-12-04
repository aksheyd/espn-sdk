use crate::error::Error;
use crate::tests::{fixture, json_ok, Servers};
use crate::{FreeAgentsParams, PlayerCardParams, PlayersParams, ProjectionsParams};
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
