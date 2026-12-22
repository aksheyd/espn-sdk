use serde::Serialize;
use smol_str::SmolStr;
use time::OffsetDateTime;

use crate::nfl_team::NflTeam;
use crate::ser;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProTeam {
    #[serde(serialize_with = "ser::shown_opt")]
    pub team: Option<NflTeam>,
    pub espn_id: i64,
    pub abbrev: SmolStr,
    pub location: SmolStr,
    pub name: SmolStr,
    pub bye_week: Option<u16>,
    #[serde(skip)]
    pub raw: crate::payload::ProTeam,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProGame {
    pub id: i64,
    pub scoring_period: Option<u16>,
    #[serde(with = "time::serde::rfc3339")]
    pub start: OffsetDateTime,
    #[serde(serialize_with = "ser::shown_opt")]
    pub home: Option<NflTeam>,
    #[serde(serialize_with = "ser::shown_opt")]
    pub away: Option<NflTeam>,
    pub start_time_tbd: Option<bool>,
    #[serde(skip)]
    pub raw: crate::payload::ProGame,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProSchedule {
    pub season: u16,
    pub teams: Vec<ProTeam>,
    pub games: Vec<ProGame>,
    #[serde(skip)]
    pub raw: crate::payload::SeasonBody,
}
