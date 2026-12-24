use smallvec::SmallVec;

use crate::error::Error;
use crate::models::player::{Player, PlayerCard, PlayerStatLine, Projection};
use crate::nfl_team::NflTeam;
use crate::payload;
use crate::position::{LineupSlot, Position};
use crate::wire::require;

pub(crate) fn player_from_payload(raw: payload::Player) -> Result<Player, Error> {
    let id = require(raw.id, "player.id")?;
    let first = raw.first_name.clone();
    let last = raw.last_name.clone();
    let full = raw.display_name();
    let position = raw.default_position_id.map(Position::from_espn);
    let nfl_team = raw.pro_team_id.and_then(NflTeam::from_espn);
    let eligible_slots: SmallVec<[LineupSlot; 8]> = raw
        .eligible_slots
        .iter()
        .map(|id| LineupSlot::from_espn(*id))
        .collect();
    let injury_status = raw.injury();
    let mut stats = Vec::new();
    for row in &raw.stats {
        if let Some(line) = stat_line(row) {
            stats.push(line);
        }
    }
    Ok(Player {
        id,
        first_name: first,
        last_name: last,
        full_name: full,
        position,
        nfl_team,
        eligible_slots,
        injury_status,
        injured: raw.injured,
        percent_owned: raw.percent_owned(),
        percent_started: raw.percent_started(),
        status: raw.roster_status(),
        on_team_id: raw.team_id(),
        stats,
        raw,
    })
}

fn stat_line(raw: &payload::PlayerStatLine) -> Option<PlayerStatLine> {
    Some(PlayerStatLine {
        season: raw.season_id,
        scoring_period: raw.scoring_period_id,
        projected: raw.projected(),
        split_type: raw.stat_split_type_id,
        applied_total: raw.applied_total,
        applied_stats: raw.f64_applied(),
        stats: raw.f64_stats(),
    })
}

pub(crate) fn kona_entry_from(raw: payload::KonaPlayer) -> Result<Player, Error> {
    player_from_payload(raw.into_player())
}

pub(crate) fn kona_players_from_payload(raw: payload::KonaBody) -> Result<Vec<Player>, Error> {
    let players = raw
        .players
        .ok_or_else(|| Error::decode("kona_player_info missing players"))?;
    let mut out = Vec::with_capacity(players.len());
    for p in players {
        match kona_entry_from(p) {
            Ok(player) => out.push(player),
            Err(_) => continue,
        }
    }
    Ok(out)
}

pub(crate) fn player_card_from_payload(raw: payload::KonaBody) -> Result<PlayerCard, Error> {
    let first = raw
        .players
        .ok_or_else(|| Error::decode("kona_playercard missing players"))?
        .into_iter()
        .next()
        .ok_or(Error::PlayerNotFound)?;
    let applied_stat_total = first.applied_stat_total;
    let player = kona_entry_from(first)?;
    Ok(PlayerCard {
        player,
        applied_stat_total,
    })
}

pub(crate) fn projections(
    players: Vec<Player>,
    season: u16,
    scoring_period: u16,
) -> Vec<Projection> {
    let mut out = Vec::new();
    for player in players {
        if let Some(line) = player.stat_line(season, scoring_period, true) {
            out.push(Projection {
                applied_total: line.applied_total,
                player,
                scoring_period,
            });
        }
    }
    out
}
