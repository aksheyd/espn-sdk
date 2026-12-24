use crate::error::Error;
use crate::models::matchup::{Boxscore, BoxscorePlayer, BoxscoreSide, Matchup, MatchupSide};
use crate::payload;
use crate::wire::player::player_from_payload;
use crate::wire::require;

pub(crate) fn scoreboard_from_payload(
    league: payload::League,
    scoring_period: u16,
) -> Result<Vec<Matchup>, Error> {
    let mut out = Vec::new();
    for raw in league.schedule {
        if !payload::covers_scoring_period(&raw, scoring_period) {
            continue;
        }
        match matchup(raw, scoring_period) {
            Ok(m) => out.push(m),
            Err(_) => continue,
        }
    }
    Ok(out)
}

fn matchup(raw: payload::Matchup, scoring_period: u16) -> Result<Matchup, Error> {
    let matchup_period = require(raw.matchup_period_id, "matchupPeriodId")?;
    let id = require(raw.id, "matchup.id")?;
    let home = side(raw.home.as_ref(), matchup_period, scoring_period)?;
    let away = side(raw.away.as_ref(), matchup_period, scoring_period)?;
    Ok(Matchup {
        id,
        matchup_period,
        home,
        away,
        winner: raw.winner_enum(),
        playoff_tier: raw.playoff_tier(),
        raw,
    })
}

fn side(
    raw: Option<&payload::MatchupSide>,
    matchup_period: u16,
    scoring_period: u16,
) -> Result<Option<MatchupSide>, Error> {
    let Some(s) = raw else {
        return Ok(None);
    };
    let points = s
        .points_for(matchup_period, scoring_period)?
        .ok_or_else(|| Error::decode("matchup side has no points"))?;
    Ok(Some(MatchupSide {
        team_id: require(s.team_id, "side.teamId")?,
        points,
        adjustment: s.adjustment,
    }))
}

pub(crate) fn boxscores_from_payload(
    league: payload::League,
    season: u16,
    scoring_period: u16,
) -> Result<Vec<Boxscore>, Error> {
    let mut out = Vec::new();
    for raw in league.schedule {
        if !payload::covers_scoring_period(&raw, scoring_period) {
            continue;
        }
        match boxscore(raw, season, scoring_period) {
            Ok(b) => out.push(b),
            Err(_) => continue,
        }
    }
    Ok(out)
}

fn boxscore(raw: payload::Matchup, season: u16, scoring_period: u16) -> Result<Boxscore, Error> {
    let matchup_period = require(raw.matchup_period_id, "matchupPeriodId")?;
    let id = require(raw.id, "matchup.id")?;
    Ok(Boxscore {
        id,
        matchup_period,
        home: box_side(raw.home.as_ref(), matchup_period, season, scoring_period)?,
        away: box_side(raw.away.as_ref(), matchup_period, season, scoring_period)?,
        winner: raw.winner_enum(),
        raw,
    })
}

fn box_side(
    raw: Option<&payload::MatchupSide>,
    matchup_period: u16,
    season: u16,
    scoring_period: u16,
) -> Result<Option<BoxscoreSide>, Error> {
    let Some(s) = raw else {
        return Ok(None);
    };
    let points = s
        .points_for(matchup_period, scoring_period)?
        .ok_or_else(|| Error::decode("matchup side has no points"))?;
    let roster = s
        .roster_for_current_scoring_period
        .as_ref()
        .or(s.roster_for_matchup_period.as_ref());
    let mut players = Vec::new();
    if let Some(roster) = roster {
        for e in &roster.entries {
            if let Ok(player) = box_player(e, season, scoring_period) {
                players.push(player);
            }
        }
    }
    Ok(Some(BoxscoreSide {
        team_id: require(s.team_id, "side.teamId")?,
        points,
        live: s.live(),
        projected_points: s.total_projected_points_live,
        players,
    }))
}

fn box_player(
    entry: &payload::RosterEntry,
    season: u16,
    scoring_period: u16,
) -> Result<BoxscorePlayer, Error> {
    let ppe = entry
        .player_pool_entry
        .as_ref()
        .ok_or_else(|| Error::decode("boxscore player missing playerPoolEntry"))?;
    let player_raw = ppe
        .player
        .clone()
        .ok_or_else(|| Error::decode("boxscore player missing player"))?;
    let mut player = player_from_payload(player_raw)?;
    if let Some(id) = ppe.id {
        player.id = id;
    }
    let points = ppe.applied_stat_total.or_else(|| {
        player
            .stat_line(season, scoring_period, false)
            .and_then(|line| line.applied_total)
    });
    let projected_points = player
        .stat_line(season, scoring_period, true)
        .and_then(|line| line.applied_total);
    Ok(BoxscorePlayer {
        player,
        lineup_slot: entry.lineup_slot(),
        points,
        projected_points,
    })
}
