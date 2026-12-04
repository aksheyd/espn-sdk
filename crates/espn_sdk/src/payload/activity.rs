use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::de::{self, Extras};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommunicationBody {
    #[serde(default)]
    pub topics: Option<Vec<Topic>>,
    #[serde(default)]
    pub messages: Option<Vec<ActivityMessage>>,
    #[serde(default)]
    pub topics_by_type: Option<BTreeMap<SmolStr, Vec<Topic>>>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Topic {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub r#type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub date: Option<i64>,
    #[serde(default)]
    pub author: Option<serde_json::Value>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub content: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub message: Option<SmolStr>,
    #[serde(default)]
    pub messages: Vec<ActivityMessage>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub total_message_count: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_deleted: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_edited: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub date_edited: Option<i64>,
    #[serde(default)]
    pub creation_info: Option<UpdateInfo>,
    #[serde(default)]
    pub last_update_info: Option<UpdateInfo>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityMessage {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub content: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub message: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub date: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub message_type_id: Option<i64>,
    #[serde(default, deserialize_with = "target")]
    pub r#for: Option<MessageTarget>,
    #[serde(default, deserialize_with = "target")]
    pub from: Option<MessageTarget>,
    #[serde(default, deserialize_with = "target")]
    pub to: Option<MessageTarget>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub target_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub topic_id: Option<SmolStr>,
    #[serde(default)]
    pub author: Option<serde_json::Value>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_alternate_format: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_deleted: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_edited: Option<bool>,
    #[serde(default)]
    pub creation_info: Option<UpdateInfo>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageTarget {
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub from_team_id: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub team_id: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub member_id: Option<SmolStr>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    #[serde(default)]
    pub client_address: Option<serde_json::Value>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub date: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub platform: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub source: Option<SmolStr>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

fn target<'de, D>(d: D) -> Result<Option<MessageTarget>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match Option::<serde_json::Value>::deserialize(d)? {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::Object(map)) => {
            MessageTarget::deserialize(serde_json::Value::Object(map))
                .map(Some)
                .map_err(serde::de::Error::custom)
        }
        Some(serde_json::Value::String(s)) if s.parse::<i64>().is_err() => {
            Ok(Some(MessageTarget {
                member_id: Some(SmolStr::new(s)),
                ..MessageTarget::default()
            }))
        }
        Some(other) => de::value_i64(&other)
            .map(|id| {
                Some(MessageTarget {
                    id: Some(id),
                    ..MessageTarget::default()
                })
            })
            .map_err(serde::de::Error::custom),
    }
}

pub type ActivityTopic = Topic;
pub type MessageTopic = Topic;
