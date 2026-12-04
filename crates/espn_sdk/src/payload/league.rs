use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use time::OffsetDateTime;

use crate::de::{self, Extras};
use crate::generated::{LineupSlot, Stat};
use crate::payload::draft::DraftDetail;
use crate::payload::pro::ProTeam;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct League {
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub id: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub season_id: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub scoring_period_id: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub game_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub segment_id: Option<i64>,
    #[serde(default)]
    pub settings: Option<LeagueSettings>,
    #[serde(default)]
    pub status: Option<LeagueStatus>,
    #[serde(default)]
    pub draft_detail: Option<DraftDetail>,
    #[serde(default)]
    pub members: Vec<crate::payload::team::Member>,
    #[serde(default)]
    pub teams: Vec<crate::payload::team::Team>,
    #[serde(default)]
    pub schedule: Vec<crate::payload::matchup::Matchup>,
    #[serde(default)]
    pub transactions: Vec<crate::payload::transaction::Transaction>,
    #[serde(default)]
    pub pending_transactions: Vec<crate::payload::transaction::Transaction>,
    #[serde(default)]
    pub position_against_opponent: Option<crate::payload::views::PositionAgainstOpponent>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl League {
    pub fn name(&self) -> &str {
        self.settings
            .as_ref()
            .map(|s| s.name.as_str())
            .unwrap_or("")
    }

    pub fn size(&self) -> Option<u32> {
        self.settings.as_ref().and_then(|s| s.size)
    }

    pub fn is_public(&self) -> Option<bool> {
        self.settings.as_ref().and_then(|s| s.is_public)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeagueSettings {
    #[serde(default, deserialize_with = "de::smol_or_empty")]
    pub name: SmolStr,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub size: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_public: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_customizable: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_auto_reactivate: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub restriction_type: Option<SmolStr>,
    #[serde(default)]
    pub acquisition_settings: Option<AcquisitionSettings>,
    #[serde(default)]
    pub draft_settings: Option<crate::payload::draft::DraftSettings>,
    #[serde(default)]
    pub finance_settings: Option<FinanceSettings>,
    #[serde(default)]
    pub roster_settings: Option<RosterSettings>,
    #[serde(default)]
    pub schedule_settings: Option<ScheduleSettings>,
    #[serde(default)]
    pub scoring_settings: Option<ScoringSettings>,
    #[serde(default)]
    pub trade_settings: Option<TradeSettings>,
    #[serde(default)]
    pub pro_teams: Vec<ProTeam>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeagueStatus {
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub current_matchup_period: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub final_scoring_period: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub first_scoring_period: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub latest_scoring_period: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub transaction_scoring_period: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_active: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_expired: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_full: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_viewable: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_to_be_deleted: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_playoff_matchup_edited: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_waiver_order_edited: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub teams_joined: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub created_as_league_type: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub current_league_type: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub activated_date: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub standings_update_date: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub waiver_last_execution_date: Option<i64>,
    #[serde(default)]
    pub previous_seasons: Vec<u16>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub requested_matchup_period_id: Option<u16>,
    #[serde(default)]
    pub waiver_process_status: BTreeMap<SmolStr, i64>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl LeagueStatus {
    pub fn activated_at(&self) -> Option<OffsetDateTime> {
        millis(self.activated_date)
    }
}

fn millis(ms: Option<i64>) -> Option<OffsetDateTime> {
    let ms = ms.filter(|n| *n != 0)?;
    crate::wire::millis_to_utc(ms).ok()
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoringSettings {
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub allow_out_of_position_scoring: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub home_team_bonus: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub matchup_tie_rule: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub matchup_tie_rule_by: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub player_rank_type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub playoff_home_team_bonus: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub playoff_matchup_tie_rule: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub playoff_matchup_tie_rule_by: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub scoring_type: Option<SmolStr>,
    #[serde(default)]
    pub scoring_items: Vec<ScoringItem>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoringItem {
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub stat_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub points: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub league_ranking: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub league_total: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_reverse_item: Option<bool>,
    #[serde(default, deserialize_with = "de::i64_map")]
    pub points_overrides: BTreeMap<i64, serde_json::Value>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl ScoringItem {
    pub fn stat(&self) -> Option<Stat> {
        self.stat_id.map(Stat::from_espn)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RosterSettings {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub auto_pilot_type_supported: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_bench_unlimited: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_using_undroppable_list: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub lineup_locktime_type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub roster_locktime_type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub move_limit: Option<i64>,
    #[serde(default, deserialize_with = "de::i64_map")]
    pub lineup_slot_counts: BTreeMap<i64, serde_json::Value>,
    #[serde(default)]
    pub lineup_slot_stat_limits: Option<serde_json::Value>,
    #[serde(default, deserialize_with = "de::i64_map")]
    pub position_limits: BTreeMap<i64, i64>,
    #[serde(default)]
    pub universe_ids: Vec<i64>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl RosterSettings {
    pub fn roster_slots(&self) -> Vec<RosterSlotCount> {
        let mut out = Vec::new();
        for (id, val) in &self.lineup_slot_counts {
            let Ok(count) = crate::de::value_i64(val) else {
                continue;
            };
            if count > 0 {
                if let Ok(count) = u32::try_from(count) {
                    out.push(RosterSlotCount {
                        slot: LineupSlot::from_espn(*id),
                        count,
                    });
                }
            }
        }
        out
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RosterSlotCount {
    pub slot: LineupSlot,
    pub count: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleSettings {
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub matchup_period_count: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub matchup_period_length: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub playoff_matchup_period_length: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub playoff_team_count: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub period_type_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub consolation_ladder_disabled: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub playoff_reseed: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub playoff_seeding_rule: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub playoff_seeding_rule_by: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub variable_playoff_matchup_period_length: Option<bool>,
    #[serde(default)]
    pub divisions: Vec<Division>,
    #[serde(default, deserialize_with = "de::i64_map")]
    pub matchup_periods: BTreeMap<i64, serde_json::Value>,
    #[serde(default, deserialize_with = "de::i64_map")]
    pub playoff_matchup_period_length_by_round: BTreeMap<i64, u16>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl ScheduleSettings {
    pub fn matchup_period_list(&self) -> BTreeMap<i64, MatchupPeriod> {
        self.matchup_periods
            .iter()
            .filter_map(|(id, val)| {
                let scoring_periods = val.as_array().map(|items| {
                    items
                        .iter()
                        .filter_map(|v| {
                            crate::de::value_i64(v)
                                .ok()
                                .and_then(|n| u16::try_from(n).ok())
                        })
                        .collect()
                })?;
                Some((
                    *id,
                    MatchupPeriod {
                        id: *id,
                        scoring_periods,
                    },
                ))
            })
            .collect()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchupPeriod {
    pub id: i64,
    pub scoring_periods: Vec<u16>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Division {
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub id: Option<i64>,
    #[serde(default, deserialize_with = "de::smol_or_empty")]
    pub name: SmolStr,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub size: Option<u32>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcquisitionSettings {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub acquisition_type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_using_acquisition_budget: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub acquisition_budget: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub acquisition_limit: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub minimum_bid: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub waiver_hours: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub final_place_transaction_eligible: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub matchup_acquisition_limit: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub matchup_limit_per_scoring_period: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub transaction_locking_enabled: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub waiver_order_reset: Option<bool>,
    #[serde(default)]
    pub waiver_process_days: Vec<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub waiver_process_hour: Option<i64>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeSettings {
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub allow_out_of_universe: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub deadline_date: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub max: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub revision_hours: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub veto_votes_required: Option<u32>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl TradeSettings {
    pub fn deadline(&self) -> Option<OffsetDateTime> {
        millis(self.deadline_date)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinanceSettings {
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub entry_fee: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub misc_fee: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub per_loss: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub per_trade: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub player_acquisition: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub player_drop: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub player_move_to_active: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    #[serde(rename = "playerMoveToIR")]
    pub player_move_to_ir: Option<f64>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}
