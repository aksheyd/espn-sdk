use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use time::OffsetDateTime;

use crate::de::{self, Extras};
use crate::generated::{NflGameStatus, NflTeam};
use crate::nfl_team::abbrev_from_wire;
use crate::wire::parse_utc;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NflScoreboard {
    #[serde(default)]
    pub events: Vec<NflEvent>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NflEvent {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub uid: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub competition_id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub date: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub status: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub summary: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub clock: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub broadcast: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub link: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub period: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub percent_complete: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub time_valid: Option<bool>,
    #[serde(default)]
    pub competitors: Vec<NflCompetitor>,
    #[serde(default)]
    pub odds: Vec<NflOdds>,
    #[serde(default)]
    pub pickcenter: Vec<serde_json::Value>,
    #[serde(default)]
    pub fantasy_source: Option<NflFantasySource>,
    #[serde(default)]
    pub full_status: Option<NflFullStatus>,
    #[serde(default)]
    pub venue: Option<NflVenue>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl NflEvent {
    pub fn when(&self) -> Option<OffsetDateTime> {
        self.date.as_deref().and_then(|s| parse_utc(s).ok())
    }

    pub fn game_status(&self) -> NflGameStatus {
        self.status
            .as_deref()
            .map(NflGameStatus::from_espn)
            .unwrap_or(NflGameStatus::Unknown)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NflCompetitor {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub abbreviation: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::smol_or_empty")]
    pub name: SmolStr,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub home_away: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub record: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub score: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub winner: Option<bool>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl NflCompetitor {
    pub fn team(&self) -> Option<NflTeam> {
        self.id
            .as_deref()
            .and_then(|s| s.parse::<i64>().ok())
            .and_then(NflTeam::from_espn)
    }

    pub fn display_abbrev(&self) -> SmolStr {
        abbrev_from_wire(self.team(), self.abbreviation.as_deref())
    }

    pub fn is_home(&self) -> bool {
        self.home_away.as_deref() == Some(crate::generated::paging::HOME_AWAY_HOME)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NflOdds {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub summary: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub spread: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub over_under: Option<f64>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NflFantasySource {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub description: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub state: Option<SmolStr>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NflFullStatus {
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub clock: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub display_clock: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub period: Option<i64>,
    #[serde(default)]
    pub r#type: Option<NflStatusType>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NflStatusType {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub name: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub state: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub description: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub detail: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub short_detail: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub completed: Option<bool>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NflVenue {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub full_name: Option<SmolStr>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}
