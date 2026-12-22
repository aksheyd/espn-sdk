use std::collections::BTreeMap;

use serde::Serialize;
use smol_str::SmolStr;
use time::OffsetDateTime;

use crate::position::LineupSlot;
use crate::ser;
use crate::stats::Stat;

/// League settings, status, scoring, roster slots, and draft detail.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct League {
    pub id: u32,
    pub season: u16,
    pub name: SmolStr,
    pub size: u32,
    pub is_public: Option<bool>,
    pub scoring_period_id: Option<u16>,
    pub status: LeagueStatus,
    pub scoring_items: Vec<ScoringItem>,
    pub roster_slots: Vec<RosterSlotCount>,
    pub schedule: ScheduleSettings,
    pub acquisition: AcquisitionSettings,
    pub trade: TradeSettings,
    pub draft: crate::models::draft::Draft,
    /// Playoff matchup-period count. `None` when `matchupPeriods` is `{}`.
    pub playoff_matchup_periods: Option<u32>,
    /// Complete typed ESPN body. Unknown keys live in `raw.extras`.
    #[serde(skip)]
    pub raw: crate::payload::League,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LeagueStatus {
    pub current_matchup_period: Option<u16>,
    pub final_scoring_period: u16,
    pub first_scoring_period: Option<u16>,
    pub latest_scoring_period: Option<u16>,
    pub is_active: Option<bool>,
    pub is_expired: Option<bool>,
    pub teams_joined: Option<u32>,
    pub previous_seasons: Vec<u16>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ScoringItem {
    pub stat_id: i64,
    #[serde(serialize_with = "ser::shown")]
    pub stat: Stat,
    pub points: Option<f64>,
    /// Per-slot overrides; key is a lineup-slot id (16 is D/ST).
    pub points_overrides: BTreeMap<i64, f64>,
    pub is_reverse_item: Option<bool>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct RosterSlotCount {
    #[serde(serialize_with = "ser::shown")]
    pub slot: LineupSlot,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ScheduleSettings {
    pub matchup_period_count: Option<u16>,
    pub matchup_period_length: Option<u16>,
    pub playoff_matchup_period_length: Option<u16>,
    pub playoff_team_count: Option<u16>,
    pub divisions: Vec<Division>,
    /// Matchup period id → scoring periods. Empty `{}` stays empty.
    pub matchup_periods: BTreeMap<i64, MatchupPeriod>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MatchupPeriod {
    pub id: i64,
    pub scoring_periods: Vec<u16>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Division {
    pub id: Option<i64>,
    pub name: SmolStr,
    pub size: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AcquisitionSettings {
    pub acquisition_type: Option<SmolStr>,
    pub is_using_acquisition_budget: Option<bool>,
    pub acquisition_budget: Option<f64>,
    pub minimum_bid: Option<f64>,
    pub waiver_hours: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TradeSettings {
    #[serde(with = "time::serde::rfc3339::option")]
    pub deadline: Option<OffsetDateTime>,
    pub max: Option<i64>,
    pub revision_hours: Option<u32>,
    pub veto_votes_required: Option<u32>,
}
