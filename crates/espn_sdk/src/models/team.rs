use serde::Serialize;
use smol_str::SmolStr;

use crate::models::player::Player;
use crate::position::LineupSlot;
use crate::ser;

/// A fantasy team.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Team {
    pub id: u32,
    pub abbrev: SmolStr,
    pub name: SmolStr,
    pub playoff_seed: Option<u32>,
    pub points: Option<f64>,
    /// ESPN `waiverRank` only.
    pub waiver_rank: Option<u32>,
    pub record: Record,
    pub owners: Vec<SmolStr>,
    pub roster: Vec<RosterEntry>,
    #[serde(skip)]
    pub raw: crate::payload::Team,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Record {
    pub wins: Option<u32>,
    pub losses: Option<u32>,
    pub ties: Option<u32>,
    pub points_for: Option<f64>,
    pub points_against: Option<f64>,
}

/// A rostered player in a lineup slot.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RosterEntry {
    /// `None` when `lineupSlotId` is absent.
    #[serde(serialize_with = "ser::shown_opt")]
    pub lineup_slot: Option<LineupSlot>,
    pub player: Player,
    pub acquisition_type: Option<SmolStr>,
}

/// One team's roster for a scoring period.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TeamRoster {
    pub team_id: u32,
    pub entries: Vec<RosterEntry>,
}
