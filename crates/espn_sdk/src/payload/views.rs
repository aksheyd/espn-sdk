use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::de::{self, Extras};
use crate::payload::team::RecordSplit;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionAgainstOpponent {
    #[serde(default, deserialize_with = "de::i64_map")]
    pub positional_ratings: BTreeMap<i64, PositionalRating>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PositionalRating {
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub average: Option<f64>,
    #[serde(default, deserialize_with = "de::i64_map")]
    pub ratings_by_opponent: BTreeMap<i64, OpponentRating>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpponentRating {
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub average: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub rank: Option<u32>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationResults {
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub division_win_pct: Option<f64>,
    #[serde(default)]
    pub mode_record: Option<RecordSplit>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub playoff_clinch_type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub playoff_pct: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub rank: Option<u32>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

/// ESPN's fantasy football game, with the season and week it is in now.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub current_season_id: Option<u16>,
    #[serde(default)]
    pub current_season: Option<GameSeason>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSeason {
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub id: Option<u16>,
    #[serde(default)]
    pub current_scoring_period: Option<ScoringPeriodRef>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub start_date: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub end_date: Option<i64>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameState {
    #[serde(default)]
    pub current_scoring_period: Option<ScoringPeriodRef>,
    #[serde(default)]
    pub settings: Option<GameSettings>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoringPeriodRef {
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub id: Option<u16>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSettings {
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub allow_league_creation: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub gated: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub pro_schedule_available: Option<bool>,
    #[serde(default)]
    pub client_flags: BTreeMap<SmolStr, serde_json::Value>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}
