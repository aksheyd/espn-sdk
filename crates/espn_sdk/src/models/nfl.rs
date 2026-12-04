use smol_str::SmolStr;
use time::OffsetDateTime;

use crate::nfl_team::NflTeam;

pub use crate::generated::NflGameStatus;

/// ESPN pickcenter market. Never the raw `details` string.
#[derive(Clone, Copy, Debug, PartialEq)]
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

#[derive(Clone, Debug, PartialEq)]
pub struct NflCompetitor {
    pub team: Option<NflTeam>,
    pub abbrev: SmolStr,
    pub name: SmolStr,
    pub home: bool,
    pub score: f64,
    pub winner: Option<bool>,
    pub record: Option<SmolStr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NflGame {
    pub id: SmolStr,
    pub start: OffsetDateTime,
    pub status: NflGameStatus,
    pub summary: Option<SmolStr>,
    pub home: Option<NflCompetitor>,
    pub away: Option<NflCompetitor>,
    pub odds: NflOdds,
    pub venue: Option<SmolStr>,
    pub raw: crate::payload::NflEvent,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NflScoreboard {
    pub start: u32,
    pub end: u32,
    pub games: Vec<NflGame>,
    pub raw: crate::payload::NflScoreboard,
}
