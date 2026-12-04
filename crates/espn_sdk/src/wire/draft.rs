use std::collections::HashMap;

use crate::error::Error;
use crate::models::draft::{Draft, DraftPick, DraftType};
use crate::models::player::Player;
use crate::payload;
use crate::position::LineupSlot;
use crate::wire::{millis_to_utc, require};

pub(crate) fn draft_from_payload(league: &payload::League) -> Result<Draft, Error> {
    let detail = league.draft_detail.clone().unwrap_or_default();
    let draft_settings = league
        .settings
        .as_ref()
        .and_then(|s| s.draft_settings.clone());
    let complete_date = match detail.complete_date {
        None | Some(0) => None,
        Some(ms) => Some(millis_to_utc(ms)?),
    };
    let (draft_type, auction_budget, pick_order) = match &draft_settings {
        Some(d) => (d.draft_type(), d.auction_budget, d.pick_order.clone()),
        None => (DraftType::Unknown, None, Vec::new()),
    };
    let mut picks = Vec::new();
    for p in &detail.picks {
        picks.push(pick(p, None)?);
    }
    Ok(Draft {
        drafted: detail.drafted,
        in_progress: detail.in_progress,
        complete_date,
        draft_type,
        auction_budget,
        pick_order,
        picks,
        raw: detail,
    })
}

fn pick(
    raw: &payload::DraftPick,
    players: Option<&HashMap<i64, Player>>,
) -> Result<DraftPick, Error> {
    let player_id = require(raw.player_id, "draft pick.playerId")?;
    let player = players.and_then(|m| m.get(&player_id)).cloned();
    Ok(DraftPick {
        id: raw.id,
        overall: raw.overall_pick_number,
        round: raw.round_id,
        round_pick: raw.round_pick_number,
        team_id: require(raw.team_id, "draft pick.teamId")?,
        player_id,
        player,
        keeper: raw.keeper,
        bid_amount: raw.bid_amount,
        lineup_slot: raw.lineup_slot_id.map(LineupSlot::from_espn),
    })
}

/// Attach players by id. Unmatched picks keep `player: None`.
pub(crate) fn attach_players(draft: &mut Draft, players: &HashMap<i64, Player>) {
    for pick in &mut draft.picks {
        pick.player = players.get(&pick.player_id).cloned();
    }
}
