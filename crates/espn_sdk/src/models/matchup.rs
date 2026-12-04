use smol_str::SmolStr;

use crate::models::player::Player;
use crate::position::LineupSlot;

pub use crate::generated::Winner;

/// Scoreboard row. A missing side is [`None`].
#[derive(Clone, Debug, PartialEq)]
pub struct Matchup {
    pub id: i64,
    pub matchup_period: u16,
    pub home: Option<MatchupSide>,
    pub away: Option<MatchupSide>,
    pub winner: Option<Winner>,
    pub playoff_tier: Option<SmolStr>,
    pub raw: crate::payload::Matchup,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MatchupSide {
    pub team_id: u32,
    /// This scoring period's points: live on a one-week row, including `0`; this week's period map on a multi-week row.
    pub points: f64,
    pub adjustment: Option<f64>,
}

/// Boxscore. Home and away are [`Option`] because ESPN omits a side on a bye.
#[derive(Clone, Debug, PartialEq)]
pub struct Boxscore {
    pub id: i64,
    pub matchup_period: u16,
    pub home: Option<BoxscoreSide>,
    pub away: Option<BoxscoreSide>,
    pub winner: Option<Winner>,
    pub raw: crate::payload::Matchup,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoxscoreSide {
    pub team_id: u32,
    /// This scoring period's points: live on a one-week row, including `0`; this week's period map on a multi-week row.
    pub points: f64,
    pub live: bool,
    pub projected_points: Option<f64>,
    pub players: Vec<BoxscorePlayer>,
}

/// Nested [`Player`] plus the slot they were in for this scoring period.
#[derive(Clone, Debug, PartialEq)]
pub struct BoxscorePlayer {
    pub player: Player,
    pub lineup_slot: Option<LineupSlot>,
    pub points: Option<f64>,
    pub projected_points: Option<f64>,
}
