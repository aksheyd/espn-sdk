use crate::tests::{fixture, json_ok, Servers};
use crate::DraftParams;
use wiremock::matchers::{method, path_regex, query_param};
use wiremock::{Match, Mock, Request};

struct FilterHasSort;

impl Match for FilterHasSort {
    fn matches(&self, request: &Request) -> bool {
        request
            .headers
            .get("x-fantasy-filter")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.contains("sortPercOwned"))
    }
}

#[tokio::test]
async fn draft_unmatched_player_is_none() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456$"))
        .and(query_param("view", "mDraftDetail"))
        .respond_with(json_ok(&fixture("draft.json")))
        .mount(&servers.fantasy)
        .await;
    // Hydration lookup. Return a pool that matches none of the pick ids.
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456$"))
        .and(query_param("view", "kona_player_info"))
        .and(FilterHasSort)
        .respond_with(json_ok(&fixture("kona_players.json")))
        .mount(&servers.fantasy)
        .await;

    let draft = client.draft(DraftParams::new(2025)).await.unwrap();
    assert_eq!(draft.picks.len(), 6);
    assert!(
        draft.picks.iter().all(|p| p.player.is_none()),
        "kona fixture ids do not match draft pick ids"
    );
}

#[tokio::test]
async fn draft_attaches_a_matching_player() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456$"))
        .and(query_param("view", "mDraftDetail"))
        .respond_with(json_ok(&fixture("draft.json")))
        .mount(&servers.fantasy)
        .await;

    let mut kona: serde_json::Value = serde_json::from_str(&fixture("kona_players.json")).unwrap();
    if let Some(p) = kona["players"].as_array_mut().and_then(|a| a.first_mut()) {
        p["id"] = serde_json::json!(4362628);
        if let Some(pl) = p.get_mut("player") {
            pl["id"] = serde_json::json!(4362628);
            pl["fullName"] = serde_json::json!("Ja'Marr Chase");
        }
    }
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456$"))
        .and(query_param("view", "kona_player_info"))
        .and(FilterHasSort)
        .respond_with(json_ok(&kona.to_string()))
        .mount(&servers.fantasy)
        .await;

    let draft = client.draft(DraftParams::new(2025)).await.unwrap();
    let first = draft.picks.iter().find(|p| p.player_id == 4362628).unwrap();
    assert_eq!(first.player.as_ref().map(|p| p.id), Some(4362628));
    let unmatched = draft.picks.iter().find(|p| p.player_id != 4362628).unwrap();
    assert!(unmatched.player.is_none());
}
