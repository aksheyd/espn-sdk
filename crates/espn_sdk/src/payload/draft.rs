use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use time::OffsetDateTime;

use crate::de::{self, Extras};
use crate::generated::{DraftType, LineupSlot};
use crate::payload::player::Player;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftDetail {
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub drafted: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub in_progress: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub complete_date: Option<i64>,
    #[serde(default)]
    pub picks: Vec<DraftPick>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl DraftDetail {
    pub fn complete_at(&self) -> Option<OffsetDateTime> {
        let ms = self.complete_date.filter(|n| *n != 0)?;
        crate::wire::millis_to_utc(ms).ok()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftPick {
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub overall_pick_number: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub round_id: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub round_pick_number: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub team_id: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub player_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub keeper: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub reserved_for_keeper: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub bid_amount: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub lineup_slot_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub member_id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub nominating_team_id: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub auto_draft_type_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub trade_locked: Option<bool>,
    #[serde(skip)]
    pub player: Option<Player>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl DraftPick {
    pub fn lineup_slot(&self) -> Option<LineupSlot> {
        self.lineup_slot_id.map(LineupSlot::from_espn)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftSettings {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub r#type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub auction_budget: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub available_date: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub date: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_trading_enabled: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub keeper_count: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub keeper_count_future: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub keeper_order_type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub league_sub_type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub order_type: Option<SmolStr>,
    #[serde(default)]
    pub pick_order: Vec<u32>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub time_per_selection: Option<i64>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl DraftSettings {
    pub fn draft_type(&self) -> DraftType {
        self.r#type
            .as_deref()
            .map(DraftType::from_espn)
            .unwrap_or(DraftType::Unknown)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub drafted: Option<bool>,
    pub in_progress: Option<bool>,
    pub complete_date: Option<OffsetDateTime>,
    pub draft_type: DraftType,
    pub auction_budget: Option<f64>,
    pub pick_order: Vec<u32>,
    pub picks: Vec<DraftPick>,
}
