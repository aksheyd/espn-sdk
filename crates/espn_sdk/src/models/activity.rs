use serde::Serialize;
use smol_str::SmolStr;
use time::OffsetDateTime;

use crate::ser;

pub use crate::generated::ActivityAction;

/// A `kona_league_communication` topic.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActivityTopic {
    pub id: SmolStr,
    pub topic_type: Option<SmolStr>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub date: Option<OffsetDateTime>,
    pub author: Option<SmolStr>,
    pub messages: Vec<ActivityMessage>,
    #[serde(skip)]
    pub raw: crate::payload::Topic,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ActivityMessage {
    pub id: SmolStr,
    pub message_type_id: Option<i64>,
    /// What the message reports. `None` for a type the SDK does not name.
    #[serde(serialize_with = "ser::shown_opt")]
    pub action: Option<ActivityAction>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub date: Option<OffsetDateTime>,
    pub content: Option<SmolStr>,
    pub target: Option<ActivityItem>,
}

/// The player who moved, the team that gave them up, and the team that got
/// them.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ActivityItem {
    pub player_id: Option<i64>,
    pub from_team_id: Option<u32>,
    pub to_team_id: Option<u32>,
}

/// A message-board topic from the `topics` array.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MessageTopic {
    pub id: SmolStr,
    pub topic_type: Option<SmolStr>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub date: Option<OffsetDateTime>,
    pub author: Option<SmolStr>,
    pub content: Option<SmolStr>,
    pub messages: Vec<ActivityMessage>,
    #[serde(skip)]
    pub raw: crate::payload::Topic,
}
