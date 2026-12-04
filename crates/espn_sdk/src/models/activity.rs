use smol_str::SmolStr;
use time::OffsetDateTime;

/// A `kona_league_communication` topic.
#[derive(Clone, Debug, PartialEq)]
pub struct ActivityTopic {
    pub id: SmolStr,
    pub topic_type: Option<SmolStr>,
    pub date: Option<OffsetDateTime>,
    pub author: Option<SmolStr>,
    pub messages: Vec<ActivityMessage>,
    pub raw: crate::payload::Topic,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActivityMessage {
    pub id: SmolStr,
    pub message_type_id: Option<i64>,
    pub date: Option<OffsetDateTime>,
    pub content: Option<SmolStr>,
    pub target: Option<ActivityItem>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActivityItem {
    pub player_id: Option<i64>,
    pub from_team_id: Option<u32>,
    pub to_team_id: Option<u32>,
}

/// A message-board topic from the `topics` array.
#[derive(Clone, Debug, PartialEq)]
pub struct MessageTopic {
    pub id: SmolStr,
    pub topic_type: Option<SmolStr>,
    pub date: Option<OffsetDateTime>,
    pub author: Option<SmolStr>,
    pub content: Option<SmolStr>,
    pub messages: Vec<ActivityMessage>,
    pub raw: crate::payload::Topic,
}
