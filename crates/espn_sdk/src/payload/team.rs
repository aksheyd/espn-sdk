use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::de::{self, Extras};
use crate::generated::LineupSlot;
use crate::payload::player::{KonaPlayer, Player};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub display_name: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub first_name: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub last_name: Option<SmolStr>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub id: Option<u32>,
    #[serde(default, deserialize_with = "de::smol_or_empty")]
    pub abbrev: SmolStr,
    #[serde(default, deserialize_with = "de::smol_or_empty")]
    pub name: SmolStr,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub location: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub nickname: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub playoff_seed: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub points: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub points_adjusted: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub points_delta: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub waiver_rank: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub division_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub current_projected_rank: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub draft_day_projected_rank: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub rank_calculated_final: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub rank_final: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub eliminated: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub elimination_matchup_period: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_active: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_transaction_locked: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub logo_type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub primary_owner: Option<SmolStr>,
    #[serde(default)]
    pub owners: Vec<SmolStr>,
    #[serde(default)]
    pub record: Option<Record>,
    #[serde(default)]
    pub roster: Option<Roster>,
    #[serde(default)]
    pub current_simulation_results: Option<crate::payload::views::SimulationResults>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub playoff_clinch_type: Option<SmolStr>,
    #[serde(default)]
    pub pending_transactions: Vec<crate::payload::transaction::Transaction>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl Team {
    pub fn owner_names(&self, members: &[Member]) -> Vec<SmolStr> {
        self.owners
            .iter()
            .map(|id| {
                members
                    .iter()
                    .find(|m| m.id.as_deref() == Some(id.as_str()))
                    .and_then(|m| m.display_name.clone())
                    .unwrap_or_else(|| SmolStr::new_static("member"))
            })
            .collect()
    }

    pub fn overall(&self) -> RecordSplit {
        self.record
            .as_ref()
            .and_then(|r| r.overall.clone())
            .unwrap_or_default()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    #[serde(default)]
    pub overall: Option<RecordSplit>,
    #[serde(default)]
    pub home: Option<RecordSplit>,
    #[serde(default)]
    pub away: Option<RecordSplit>,
    #[serde(default)]
    pub division: Option<RecordSplit>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordSplit {
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub wins: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub losses: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub ties: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub points_for: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub points_against: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub percentage: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub games_back: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub streak_length: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub streak_type: Option<SmolStr>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Roster {
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub applied_stat_total: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub trade_reserved_entries: Option<i64>,
    #[serde(default)]
    pub entries: Vec<RosterEntry>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RosterEntry {
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub player_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub lineup_slot_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub status: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub injury_status: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub acquisition_type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub acquisition_date: Option<i64>,
    #[serde(default)]
    pub pending_transaction_ids: Option<serde_json::Value>,
    #[serde(default)]
    pub player_pool_entry: Option<KonaPlayer>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl RosterEntry {
    pub fn lineup_slot(&self) -> Option<LineupSlot> {
        self.lineup_slot_id.map(LineupSlot::from_espn)
    }

    pub fn player(&self) -> Player {
        self.player_pool_entry
            .clone()
            .map(KonaPlayer::into_player)
            .unwrap_or_default()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TeamRoster {
    pub team_id: Option<u32>,
    pub entries: Vec<RosterEntry>,
}
