use serde_json::Value;
use smol_str::SmolStr;

use crate::error::Error;
use crate::generated::cookies as cookie_cfg;
use crate::models::activity::{ActivityItem, ActivityMessage, ActivityTopic, MessageTopic};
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
    Ok(ActivityMessage {
        id: id_of(&raw.id)?,
        message_type_id: raw.message_type_id,
        date: millis(raw.date)?,
        content: raw.content.clone().or(raw.message.clone()),
        target: target_of(raw),
    })
}

fn target_of(raw: &payload::ActivityMessage) -> Option<ActivityItem> {
    if raw.r#for.is_none() && raw.to.is_none() && raw.target_id.is_none() {
        return None;
    }
    let player_id = raw.target_id.or(raw.r#for.as_ref().and_then(|f| f.id));
    let from_team_id = raw
        .from
        .as_ref()
        .and_then(|f| f.id.and_then(|n| u32::try_from(n).ok()))
        .or(raw.to.as_ref().and_then(|t| t.from_team_id))
        .filter(|id| *id > 0);
    let to_team_id = raw
        .to
        .as_ref()
        .and_then(|t| match t.id.or(t.team_id.map(i64::from)) {
            Some(n) if n > 0 => u32::try_from(n).ok(),
            _ => None,
        });
    Some(ActivityItem {
        player_id,
        from_team_id,
        to_team_id,
    })
}

fn millis(ms: Option<i64>) -> Result<Option<time::OffsetDateTime>, Error> {
    match ms {
        None | Some(0) => Ok(None),
        Some(ms) => Ok(Some(millis_to_utc(ms)?)),
    }
}
