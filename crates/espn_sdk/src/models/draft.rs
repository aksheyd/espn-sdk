use time::OffsetDateTime;

use crate::models::player::Player;

pub use crate::generated::DraftType;

#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub drafted: Option<bool>,
    pub in_progress: Option<bool>,
    pub complete_date: Option<OffsetDateTime>,
    pub draft_type: DraftType,
    pub auction_budget: Option<f64>,
    pub pick_order: Vec<u32>,
    pub picks: Vec<DraftPick>,
    pub raw: crate::payload::DraftDetail,
}

/// An unmatched `playerId` leaves [`DraftPick::player`] as [`None`].
#[derive(Clone, Debug, PartialEq)]
pub struct DraftPick {
    pub id: Option<i64>,
    pub overall: Option<u32>,
    pub round: Option<u32>,
    pub round_pick: Option<u32>,
    pub team_id: u32,
    pub player_id: i64,
    pub player: Option<Player>,
    pub keeper: Option<bool>,
    pub bid_amount: Option<f64>,
    /// `None` when `lineupSlotId` is absent.
    pub lineup_slot: Option<crate::position::LineupSlot>,
}
