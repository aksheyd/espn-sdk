use crate::tests::{fixture, mount_league, Servers};
use crate::{BoxscoreParams, ScoreboardParams};

#[tokio::test]
async fn scoreboard_maps_sides_and_winner() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    mount_league(&servers.fantasy, &fixture("matchup_score.json")).await;
    let board = client
        .scoreboard(ScoreboardParams::new(2025, 1))
        .await
        .unwrap();
    assert_eq!(board.len(), 4);
    assert!(board[0].home.is_some());
    assert!(board[0].away.is_some());
    assert!(board[0].winner.is_some());
    assert!(board[0].home.as_ref().unwrap().points.is_finite());
}

#[tokio::test]
async fn boxscores_nest_players() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    mount_league(&servers.fantasy, &fixture("boxscore.json")).await;
    let boxes = client
        .boxscores(BoxscoreParams::new(2025, 1))
        .await
        .unwrap();
    assert_eq!(boxes.len(), 2);
    let home = boxes[0].home.as_ref().unwrap();
    assert!(!home.players.is_empty());
    assert!(!home.players[0].player.full_name.is_empty());
    assert!(!home.live);
    let jefferson = boxes
        .iter()
        .filter_map(|b| b.away.as_ref())
        .flat_map(|side| side.players.iter())
        .find(|p| p.player.full_name.as_str() == "Justin Jefferson")
        .unwrap();
    assert_eq!(jefferson.points, Some(10.8));
}

#[tokio::test]
async fn boxscore_live_zero_uses_key_presence() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    mount_league(&servers.fantasy, &fixture("boxscore_live0.json")).await;
    let boxes = client
        .boxscores(BoxscoreParams::new(2025, 1))
        .await
        .unwrap();
    let home = boxes[0].home.as_ref().unwrap();
    assert!(home.live);
    assert_eq!(home.points, 0.0);
    assert_eq!(home.projected_points, Some(12.5));
}

#[tokio::test]
async fn boxscore_missing_side_is_none() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    mount_league(&servers.fantasy, &fixture("boxscore_bye.json")).await;
    let boxes = client
        .boxscores(BoxscoreParams::new(2025, 1))
        .await
        .unwrap();
    assert!(boxes[0].home.is_some());
    assert!(boxes[0].away.is_none());
}

#[tokio::test]
async fn scoreboard_keeps_multi_week_playoff_row() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    let body = r#"{
        "schedule": [
            {
                "id": 61,
                "matchupPeriodId": 16,
                "winner": "HOME",
                "playoffTierType": "WINNERS_BRACKET",
                "home": {
                    "teamId": 5,
                    "totalPoints": 198.42,
                    "totalPointsLive": 198.42,
                    "pointsByScoringPeriod": { "16": 129.02, "17": 69.4 }
                },
                "away": {
                    "teamId": 4,
                    "totalPoints": 197.66,
                    "totalPointsLive": 197.66,
                    "pointsByScoringPeriod": { "16": 100.0, "17": 97.66 }
                }
            }
        ]
    }"#;
    mount_league(&servers.fantasy, body).await;

    let week17 = client
        .scoreboard(ScoreboardParams::new(2025, 17))
        .await
        .unwrap();
    assert_eq!(week17.len(), 1);
    assert_eq!(week17[0].matchup_period, 16);
    assert_eq!(week17[0].home.as_ref().unwrap().points, 69.4);
    assert_eq!(week17[0].away.as_ref().unwrap().points, 97.66);

    let week17_box = client
        .boxscores(BoxscoreParams::new(2025, 17))
        .await
        .unwrap();
    assert_eq!(week17_box.len(), 1);
    let home17 = week17_box[0].home.as_ref().unwrap();
    let away17 = week17_box[0].away.as_ref().unwrap();
    assert!(home17.live);
    assert!(away17.live);
    assert_eq!(home17.points, 69.4);
    assert_eq!(away17.points, 97.66);

    let week16 = client
        .scoreboard(ScoreboardParams::new(2025, 16))
        .await
        .unwrap();
    assert_eq!(week16.len(), 1);
    assert_eq!(week16[0].home.as_ref().unwrap().points, 129.02);
    assert_eq!(week16[0].away.as_ref().unwrap().points, 100.0);
    let week16_box = client
        .boxscores(BoxscoreParams::new(2025, 16))
        .await
        .unwrap();
    assert_eq!(week16_box[0].home.as_ref().unwrap().points, 129.02);
    assert_eq!(week16_box[0].away.as_ref().unwrap().points, 100.0);

    let week1 = client
        .scoreboard(ScoreboardParams::new(2025, 1))
        .await
        .unwrap();
    assert!(week1.is_empty());
}

#[tokio::test]
async fn side_points_without_period_map_use_total_points() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    let body = r#"{
        "schedule": [
            {
                "id": 1,
                "matchupPeriodId": 1,
                "home": { "teamId": 1, "totalPoints": 88.5 },
                "away": { "teamId": 2, "totalPoints": 71.0, "pointsByScoringPeriod": {} }
            }
        ]
    }"#;
    mount_league(&servers.fantasy, body).await;
    let board = client
        .scoreboard(ScoreboardParams::new(2025, 1))
        .await
        .unwrap();
    assert_eq!(board[0].home.as_ref().unwrap().points, 88.5);
    assert_eq!(board[0].away.as_ref().unwrap().points, 71.0);
    let boxes = client
        .boxscores(BoxscoreParams::new(2025, 1))
        .await
        .unwrap();
    assert_eq!(boxes[0].home.as_ref().unwrap().points, 88.5);
    assert_eq!(boxes[0].away.as_ref().unwrap().points, 71.0);
}

#[tokio::test]
async fn period_map_zero_is_kept_when_live_is_absent() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    let body = r#"{
        "schedule": [
            {
                "id": 2,
                "matchupPeriodId": 1,
                "home": {
                    "teamId": 1,
                    "totalPoints": 88.5,
                    "pointsByScoringPeriod": { "1": 0.0 }
                },
                "away": { "teamId": 2, "totalPoints": 10.0 }
            }
        ]
    }"#;
    mount_league(&servers.fantasy, body).await;
    let board = client
        .scoreboard(ScoreboardParams::new(2025, 1))
        .await
        .unwrap();
    assert_eq!(board[0].home.as_ref().unwrap().points, 0.0);
    assert_eq!(board[0].away.as_ref().unwrap().points, 10.0);
    let boxes = client
        .boxscores(BoxscoreParams::new(2025, 1))
        .await
        .unwrap();
    let home = boxes[0].home.as_ref().unwrap();
    assert!(!home.live);
    assert_eq!(home.points, 0.0);
}

#[tokio::test]
async fn period_map_bad_sibling_does_not_decode_fail_the_row() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    let body = r#"{
        "schedule": [
            {
                "id": 3,
                "matchupPeriodId": 1,
                "home": {
                    "teamId": 1,
                    "totalPoints": 88.5,
                    "pointsByScoringPeriod": { "1": 12.5, "bad": "nope", "2": {} }
                },
                "away": {
                    "teamId": 2,
                    "totalPoints": 10.0,
                    "pointsByScoringPeriod": { "not-a-number": 1, "1": 9.0 }
                }
            }
        ]
    }"#;
    mount_league(&servers.fantasy, body).await;
    let board = client
        .scoreboard(ScoreboardParams::new(2025, 1))
        .await
        .unwrap();
    assert_eq!(board[0].home.as_ref().unwrap().points, 12.5);
    assert_eq!(board[0].away.as_ref().unwrap().points, 9.0);
    let boxes = client
        .boxscores(BoxscoreParams::new(2025, 1))
        .await
        .unwrap();
    assert_eq!(boxes[0].home.as_ref().unwrap().points, 12.5);
    assert_eq!(boxes[0].away.as_ref().unwrap().points, 9.0);
}

#[test]
fn unplayed_matchup_with_null_score_by_stat_decodes() {
    let body = serde_json::json!({
        "schedule": [{
            "id": 53,
            "matchupPeriodId": 14,
            "away": {"teamId": 1, "cumulativeScore": {"wins": 0, "losses": 0, "ties": 0, "scoreByStat": null}},
            "home": {"teamId": 2, "cumulativeScore": {"wins": 0, "losses": 0, "ties": 0, "scoreByStat": {}}}
        }]
    });
    let league: crate::payload::League = crate::de::from_value(&body, "body").unwrap();
    let away = league.schedule[0].away.as_ref().unwrap();
    assert_eq!(away.cumulative_score.as_ref().unwrap().score_by_stat, None);
    let home = league.schedule[0].home.as_ref().unwrap();
    assert_eq!(
        home.cumulative_score.as_ref().unwrap().score_by_stat,
        Some(Default::default())
    );
}

#[tokio::test]
async fn a_broken_player_does_not_drop_the_matchup() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    let mut body: serde_json::Value = serde_json::from_str(&fixture("boxscore.json")).unwrap();
    let entries = &mut body["schedule"][0]["home"]["rosterForCurrentScoringPeriod"]["entries"];
    let sent = entries.as_array().unwrap().len();
    entries[0]["playerPoolEntry"] = serde_json::Value::Null;
    mount_league(&servers.fantasy, &body.to_string()).await;
    let boxes = client
        .boxscores(BoxscoreParams::new(2025, 1))
        .await
        .unwrap();
    assert_eq!(boxes.len(), 2);
    assert_eq!(boxes[0].home.as_ref().unwrap().players.len(), sent - 1);
}
