use serde::Serialize;
use smol_str::SmolStr;
use time::OffsetDateTime;

use crate::nfl_team::NflTeam;
use crate::ser;

pub use crate::generated::NflGameStatus;

/// ESPN pickcenter market. Never the raw `details` string.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum NflOdds {
    /// A quoted market. `spread` is ESPN's home-relative number.
    Market {
        spread: f64,
        over_under: Option<f64>,
        home_moneyline: Option<i32>,
        away_moneyline: Option<i32>,
    },
    /// ESPN sent no market for this game.
    Absent,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NflCompetitor {
    #[serde(serialize_with = "ser::shown_opt")]
    pub team: Option<NflTeam>,
    pub abbrev: SmolStr,
    pub name: SmolStr,
    pub home: bool,
    /// `None` before kickoff.
    pub score: Option<f64>,
    pub winner: Option<bool>,
    pub record: Option<SmolStr>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NflGame {
    pub id: SmolStr,
    #[serde(with = "time::serde::rfc3339")]
    pub start: OffsetDateTime,
    #[serde(serialize_with = "ser::shown")]
    pub status: NflGameStatus,
    pub summary: Option<SmolStr>,
    pub home: Option<NflCompetitor>,
    pub away: Option<NflCompetitor>,
    pub odds: NflOdds,
    pub venue: Option<SmolStr>,
    #[serde(skip)]
    pub raw: crate::payload::NflEvent,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NflScoreboard {
    pub start: u32,
    pub end: u32,
    pub games: Vec<NflGame>,
    #[serde(skip)]
    pub raw: crate::payload::NflScoreboard,
}
