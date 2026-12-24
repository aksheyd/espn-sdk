use serde_json::json;
use wiremock::matchers::{method, path_regex};
use wiremock::Mock;

use crate::tests::{fixture, json_ok, mount_league, Servers};
use crate::{Error, HistoryBody, LeagueParams, TeamsParams};

#[tokio::test]
async fn league_body_keeps_an_unknown_key() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    let mut body: serde_json::Value =
        serde_json::from_str(&fixture("league_settings.json")).unwrap();
    body["brandNewKey"] = json!({"kept": true});
    mount_league(&servers.fantasy, &body.to_string()).await;

    let got = client.league_body(LeagueParams::new(2025)).await.unwrap();
    let HistoryBody::One(league) = got else {
        panic!("modern league body must stay one object");
    };
    assert_eq!(
        league.extras.get("brandNewKey"),
        Some(&json!({"kept": true}))
    );
}

#[tokio::test]
async fn history_league_body_stays_an_array() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(path_regex(r"/leagueHistory/123456$"))
        .respond_with(json_ok(&fixture("history_2017.json")))
        .mount(&servers.fantasy)
        .await;

    let got = client.league_body(LeagueParams::new(2017)).await.unwrap();
    let HistoryBody::Many(items) = got else {
        panic!("history league body must stay an array");
    };
    assert!(!items.is_empty());
    let mapped = client.league(LeagueParams::new(2017)).await.unwrap();
    assert_eq!(mapped.season, 2017);
}

#[tokio::test]
async fn text_is_exactly_what_espn_sent() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    let sent = "{\"teams\": [{\"id\":1,\n \"points\":7, \"new\":0.1000}],  \"id\":123456}";
    mount_league(&servers.fantasy, sent).await;
    let params = TeamsParams::new(2025);
    let text = client.text(|c| async move { c.teams_body(params).await });
    assert_eq!(text.await.unwrap(), sent);
}

#[tokio::test]
async fn text_still_checks_the_known_fields() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    mount_league(
        &servers.fantasy,
        r#"{"teams":[{"id":1,"record":"changed"}]}"#,
    )
    .await;
    let params = TeamsParams::new(2025);
    let text = client.text(|c| async move { c.teams_body(params).await });
    match text.await.unwrap_err() {
        Error::Decode(e) => assert_eq!(e.field(), Some("teams[0].record")),
        other => panic!("{other:?}"),
    }
}
