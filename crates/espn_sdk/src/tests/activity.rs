use crate::error::Error;
use crate::tests::{fixture, json_ok, Servers};
use crate::{ActivityAction, ActivityParams, MessageBoardParams};
use wiremock::matchers::{method, path_regex, query_param};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn recent_activity_maps_topics() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456/communication/$"))
        .and(query_param("view", "kona_league_communication"))
        .respond_with(json_ok(&fixture("communication_topics.json")))
        .mount(&servers.communication)
        .await;
    let topics = client
        .recent_activity(ActivityParams::new(2025).limit(10))
        .await
        .unwrap();
    assert_eq!(topics.len(), 1);
    assert_eq!(
        topics[0].topic_type.as_deref(),
        Some("ACTIVITY_TRANSACTIONS")
    );
    let target = topics[0].messages[0].target.as_ref().unwrap();
    assert_eq!(target.player_id, Some(4373626));
    assert_eq!(target.to_team_id, Some(8));
}

#[tokio::test]
async fn message_board_maps_topics() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456/communication/$"))
        .and(query_param("view", "kona_league_messageboard"))
        .respond_with(json_ok(&fixture("message_board.json")))
        .mount(&servers.communication)
        .await;
    let topics = client
        .message_board(MessageBoardParams::new(2025))
        .await
        .unwrap();
    assert_eq!(topics.len(), 1);
    assert_eq!(topics[0].id.as_str(), "mb-1");
    assert_eq!(topics[0].content.as_deref(), Some("message text"));
}

#[tokio::test]
async fn message_board_reads_topics_by_type() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456/communication/$"))
        .respond_with(json_ok(
            r#"{"topicsByType":{"MSG_BOARD_MATCHUP":[],"MSG_BOARD":[{"id":"mb-2","type":"MSG_BOARD"}]}}"#,
        ))
        .mount(&servers.communication)
        .await;
    let topics = client
        .message_board(MessageBoardParams::new(2025))
        .await
        .unwrap();
    assert_eq!(topics.len(), 1);
    assert_eq!(topics[0].id.as_str(), "mb-2");
}

#[tokio::test]
async fn message_board_without_topics_is_decode() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456/communication/$"))
        .respond_with(json_ok(r#"{"other":1}"#))
        .mount(&servers.communication)
        .await;
    let err = client
        .message_board(MessageBoardParams::new(2025))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Decode(_)));
}

#[test]
fn unparseable_id_is_decode_and_swid_is_not_author() {
    use crate::wire;
    let bad = serde_json::json!({"topics":[{"id":{"nested":true},"type":"MSG_BOARD"}]});
    let bad_err = crate::de::from_value::<crate::payload::CommunicationBody>(&bad, "message board")
        .unwrap_err();
    assert!(matches!(bad_err, Error::Decode(_)));
    let swid = serde_json::json!({
        "topics": [{
            "id": "t1",
            "type": "MSG_BOARD",
            "author": {"id": "{00000000-0000-0000-0000-000000000001}"}
        }]
    });
    let swid_raw: crate::payload::CommunicationBody = serde_json::from_value(swid).unwrap();
    let topics = wire::activity::message_topics_from_payload(swid_raw).unwrap();
    assert_eq!(topics[0].author, None);
}

#[tokio::test]
async fn communication_404_is_not_found_and_does_not_retry() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456/communication/$"))
        .respond_with(
            ResponseTemplate::new(404)
                .set_body_raw(fixture("communication_404.json"), "application/json"),
        )
        .expect(1)
        .mount(&servers.communication)
        .await;
    Mock::given(method("GET"))
        .and(path_regex(r"/leagueHistory/123456/communication/$"))
        .respond_with(json_ok(&fixture("communication_topics.json")))
        .expect(0)
        .mount(&servers.communication)
        .await;
    let err = client
        .recent_activity(ActivityParams::new(2025))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::NotFound));
}

#[tokio::test]
async fn settings_message_from_a_member_decodes_and_maps() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    let body = serde_json::json!({
        "topicsByType": {
            "ACTIVITY_SETTINGS": [{
                "id": "t-settings",
                "type": "ACTIVITY_SETTINGS",
                "messages": [{
                    "id": "m-settings",
                    "messageTypeId": 1,
                    "from": "{00000000-0000-0000-0000-000000000002}",
                    "to": 3,
                    "targetId": 123456
                }]
            }]
        }
    });
    Mock::given(method("GET"))
        .and(path_regex(r"/leagues/123456/communication/$"))
        .respond_with(json_ok(&body.to_string()))
        .mount(&servers.communication)
        .await;
    let raw = client
        .message_board_body(MessageBoardParams::new(2026))
        .await
        .unwrap();
    let raw = raw.one().unwrap().clone();
    let by_type = raw.topics_by_type.as_ref().unwrap();
    let msg = &by_type["ACTIVITY_SETTINGS"][0].messages[0];
    let from = msg.from.as_ref().unwrap();
    assert_eq!(
        from.member_id.as_deref(),
        Some("{00000000-0000-0000-0000-000000000002}")
    );
    assert_eq!(from.id, None);
    assert_eq!(msg.to.as_ref().unwrap().id, Some(3));
    let topics = client
        .message_board(MessageBoardParams::new(2026))
        .await
        .unwrap();
    assert_eq!(topics[0].id.as_str(), "t-settings");
}

#[test]
fn each_action_names_the_teams_the_player_moved_between() {
    let cases = [
        (
            178,
            json(None, None, 8),
            ActivityAction::FreeAgentAdded,
            None,
            Some(8),
        ),
        (
            180,
            json(None, None, 8),
            ActivityAction::WaiverAdded,
            None,
            Some(8),
        ),
        (
            179,
            json(None, None, 8),
            ActivityAction::Dropped,
            Some(8),
            None,
        ),
        (
            181,
            json(None, None, 8),
            ActivityAction::Dropped,
            Some(8),
            None,
        ),
        (
            239,
            json(Some(8), Some(21), -1),
            ActivityAction::Dropped,
            Some(8),
            None,
        ),
        (
            244,
            json(None, Some(2), 8),
            ActivityAction::Traded,
            Some(2),
            Some(8),
        ),
    ];
    for (type_id, mut message, action, from, to) in cases {
        message["messageTypeId"] = type_id.into();
        let got = only_message(message);
        assert_eq!(got.action, Some(action), "{type_id}");
        let target = got.target.unwrap();
        assert_eq!(target.player_id, Some(4427095));
        assert_eq!(
            (target.from_team_id, target.to_team_id),
            (from, to),
            "{type_id}"
        );
    }
    let mut other = json(None, None, 8);
    other["messageTypeId"] = 1.into();
    let got = only_message(other);
    assert_eq!(
        (got.action, got.target, got.message_type_id),
        (None, None, Some(1))
    );
}

fn json(r#for: Option<i64>, from: Option<i64>, to: i64) -> serde_json::Value {
    serde_json::json!({"id": "m", "targetId": 4427095, "for": r#for, "from": from, "to": to})
}

fn only_message(message: serde_json::Value) -> crate::ActivityMessage {
    let body = serde_json::json!({"topics": [{"id": "t", "messages": [message]}]});
    let raw = serde_json::from_value(body).unwrap();
    let topics = crate::wire::activity::activity_from_body(raw).unwrap();
    topics[0].messages[0].clone()
}
