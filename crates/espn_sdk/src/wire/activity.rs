use serde_json::Value;
use smol_str::SmolStr;

use crate::error::Error;
use crate::generated::cookies as cookie_cfg;
use crate::generated::paging;
use crate::models::activity::{
    ActivityAction, ActivityItem, ActivityMessage, ActivityTopic, MessageTopic,
};
use crate::payload;
use crate::wire::millis_to_utc;

pub(crate) fn activity_from_body(
    raw: payload::CommunicationBody,
) -> Result<Vec<ActivityTopic>, Error> {
    match raw.topics {
        Some(topics) => activity_from_topics(topics),
        None if raw.messages.is_none() && raw.extras.is_empty() => Ok(Vec::new()),
        None => Err(Error::decode("communication missing topics")),
    }
}

fn activity_from_topics(raw: Vec<payload::Topic>) -> Result<Vec<ActivityTopic>, Error> {
    let mut out = Vec::new();
    for t in raw {
        match activity_topic(t) {
            Ok(topic) => out.push(topic),
            Err(_) => continue,
        }
    }
    Ok(out)
}

pub(crate) fn message_topics_from_payload(
    raw: payload::CommunicationBody,
) -> Result<Vec<MessageTopic>, Error> {
    let topics = match (raw.topics, raw.topics_by_type) {
        (Some(topics), _) => topics,
        (None, Some(by_type)) => by_type.into_values().flatten().collect(),
        (None, None) => return Err(Error::decode("message board missing topics")),
    };
    let mut out = Vec::new();
    for t in topics {
        out.push(message_topic(t)?);
    }
    Ok(out)
}

fn activity_topic(raw: payload::Topic) -> Result<ActivityTopic, Error> {
    Ok(ActivityTopic {
        id: id_of(&raw.id)?,
        topic_type: raw.r#type.clone(),
        date: millis(raw.date)?,
        author: author_of(raw.author.as_ref()),
        messages: messages_of(&raw.messages)?,
        raw,
    })
}

fn message_topic(raw: payload::Topic) -> Result<MessageTopic, Error> {
    Ok(MessageTopic {
        id: id_of(&raw.id)?,
        topic_type: raw.r#type.clone(),
        date: millis(raw.date)?,
        author: author_of(raw.author.as_ref()),
        content: raw.content.clone().or(raw.message.clone()),
        messages: messages_of(&raw.messages)?,
        raw,
    })
}

fn id_of(id: &Option<SmolStr>) -> Result<SmolStr, Error> {
    crate::wire::require(id.clone(), "topic.id")
}

fn author_of(author: Option<&Value>) -> Option<SmolStr> {
    match author {
        Some(Value::String(s)) => {
            if !s.is_empty() && !cookie_cfg::looks_like_swid(s) {
                Some(SmolStr::new(s))
            } else {
                None
            }
        }
        Some(Value::Object(map)) => map
            .get("displayName")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty() && !cookie_cfg::looks_like_swid(s))
            .map(SmolStr::new),
        _ => None,
    }
}

fn messages_of(items: &[payload::ActivityMessage]) -> Result<Vec<ActivityMessage>, Error> {
    let mut out = Vec::with_capacity(items.len());
    for m in items {
        match message(m) {
            Ok(row) => out.push(row),
            Err(_) => continue,
        }
    }
    Ok(out)
}

fn message(raw: &payload::ActivityMessage) -> Result<ActivityMessage, Error> {
    let action = raw.message_type_id.and_then(action_of);
    Ok(ActivityMessage {
        id: id_of(&raw.id)?,
        message_type_id: raw.message_type_id,
        action,
        date: millis(raw.date)?,
        content: raw.content.clone().or(raw.message.clone()),
        target: action.map(|action| target_of(raw, action)),
    })
}

fn action_of(message_type_id: i64) -> Option<ActivityAction> {
    match message_type_id {
        paging::ACTIVITY_FREE_AGENT_ADDED_TYPE_ID => Some(ActivityAction::FreeAgentAdded),
        paging::ACTIVITY_WAIVER_ADDED_TYPE_ID => Some(ActivityAction::WaiverAdded),
        paging::ACTIVITY_FREE_AGENT_DROPPED_TYPE_ID
        | paging::ACTIVITY_WAIVER_DROPPED_TYPE_ID
        | paging::ACTIVITY_ROSTER_DROPPED_TYPE_ID => Some(ActivityAction::Dropped),
        paging::ACTIVITY_TRADED_TYPE_ID => Some(ActivityAction::Traded),
        _ => None,
    }
}

/// ESPN's `from`, `to`, and `for` change meaning with the message type. In a
/// drop, `to` is the team that dropped the player, except on a roster drop,
/// where that team is `for` and `from` is the lineup slot.
fn target_of(raw: &payload::ActivityMessage, action: ActivityAction) -> ActivityItem {
    let (from, to) = match action {
        ActivityAction::FreeAgentAdded | ActivityAction::WaiverAdded => (&None, &raw.to),
        ActivityAction::Dropped
            if raw.message_type_id == Some(paging::ACTIVITY_ROSTER_DROPPED_TYPE_ID) =>
        {
            (&raw.r#for, &None)
        }
        ActivityAction::Dropped => (&raw.to, &None),
        ActivityAction::Traded => (&raw.from, &raw.to),
    };
    ActivityItem {
        player_id: raw.target_id,
        from_team_id: team_of(from),
        to_team_id: team_of(to),
    }
}

fn team_of(target: &Option<payload::MessageTarget>) -> Option<u32> {
    let id = target.as_ref()?.id?;
    u32::try_from(id).ok().filter(|id| *id > 0)
}

fn millis(ms: Option<i64>) -> Result<Option<time::OffsetDateTime>, Error> {
    match ms {
        None | Some(0) => Ok(None),
        Some(ms) => Ok(Some(millis_to_utc(ms)?)),
    }
}
