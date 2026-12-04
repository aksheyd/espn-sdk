use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::de::{self, Extras};
use crate::generated::NflTeam;
use crate::nfl_team::abbrev_from_wire;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProTeam {
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub abbrev: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::smol_or_empty")]
    pub location: SmolStr,
    #[serde(default, deserialize_with = "de::smol_or_empty")]
    pub name: SmolStr,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub display: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub bye_week: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub universe_id: Option<i64>,
    #[serde(default, deserialize_with = "de::i64_map")]
    pub pro_games_by_scoring_period: BTreeMap<i64, serde_json::Value>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl ProTeam {
    pub fn espn_id(&self) -> Option<i64> {
        self.id
    }

    pub fn team(&self) -> Option<NflTeam> {
        self.id.and_then(NflTeam::from_espn)
    }

    pub fn display_abbrev(&self) -> SmolStr {
        abbrev_from_wire(self.team(), self.abbrev.as_deref())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProGame {
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub home_pro_team_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub away_pro_team_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub date: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub scoring_period_id: Option<u16>,
    #[serde(default, rename = "startTimeTBD", deserialize_with = "de::opt_bool")]
    pub start_time_tbd: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub stats_official: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub valid_for_locking: Option<bool>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonBody {
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub display: Option<bool>,
    #[serde(default)]
    pub settings: Option<SeasonSettings>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeasonSettings {
    #[serde(default)]
    pub pro_teams: Vec<ProTeam>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProSchedule {
    pub season: u16,
    pub teams: Vec<ProTeam>,
}
