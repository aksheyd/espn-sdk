use smol_str::SmolStr;
use time::OffsetDateTime;

use crate::nfl_team::NflTeam;

#[derive(Clone, Debug, PartialEq)]
pub struct ProTeam {
    pub team: Option<NflTeam>,
    pub espn_id: i64,
    pub abbrev: SmolStr,
    pub location: SmolStr,
    pub name: SmolStr,
    pub bye_week: Option<u16>,
    pub raw: crate::payload::ProTeam,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProGame {
    pub id: i64,
    pub scoring_period: Option<u16>,
    pub start: OffsetDateTime,
    pub home: Option<NflTeam>,
    pub away: Option<NflTeam>,
    pub start_time_tbd: Option<bool>,
    pub raw: crate::payload::ProGame,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProSchedule {
    pub season: u16,
    pub teams: Vec<ProTeam>,
    pub games: Vec<ProGame>,
    pub raw: crate::payload::SeasonBody,
}
