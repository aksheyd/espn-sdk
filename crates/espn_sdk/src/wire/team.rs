use std::collections::HashMap;

use smol_str::SmolStr;

use crate::error::Error;
use crate::generated::paging;
use crate::models::player::Player;
use crate::models::team::{Record, RosterEntry, Team, TeamRoster};
use crate::payload;
use crate::position::LineupSlot;
use crate::wire::player::player_from_payload;
use crate::wire::require;

pub(crate) fn teams_from_payload(league: payload::League) -> Result<Vec<Team>, Error> {
    let members = member_names(&league.members);
    let mut out = Vec::with_capacity(league.teams.len());
    for t in league.teams {
        match team(t, &members) {
            Ok(row) => out.push(row),
            Err(_) => continue,
        }
    }
    Ok(out)
}

fn member_names(members: &[payload::Member]) -> HashMap<SmolStr, SmolStr> {
    let mut out = HashMap::new();
    for m in members {
        let Some(id) = &m.id else {
            continue;
        };
        if id.is_empty() {
            continue;
        }
        let name = m
            .display_name
            .clone()
            .filter(|s| !s.is_empty())
            .or_else(|| m.first_name.clone())
            .unwrap_or_else(|| SmolStr::new_static(paging::OWNER_FALLBACK));
        out.insert(id.clone(), name);
    }
    out
}

fn team_name(raw: &payload::Team) -> SmolStr {
    if !raw.name.is_empty() {
        return raw.name.clone();
    }
    let loc = raw.location.as_deref().unwrap_or("");
    let nick = raw.nickname.as_deref().unwrap_or("");
    let mut n = String::from(loc);
    if !nick.is_empty() {
        if !n.is_empty() {
            n.push(' ');
        }
        n.push_str(nick);
    }
    SmolStr::new(n)
}

fn team(raw: payload::Team, members: &HashMap<SmolStr, SmolStr>) -> Result<Team, Error> {
    let id = require(raw.id, "team.id")?;
    let mut owners = Vec::new();
    for oid in &raw.owners {
        owners.push(
            members
                .get(oid)
                .cloned()
                .unwrap_or_else(|| SmolStr::new_static(paging::OWNER_FALLBACK)),
        );
    }
    let record = record(raw.record.as_ref());
    let roster = roster_entries(raw.roster.as_ref())?;
    Ok(Team {
        id,
        abbrev: raw.abbrev.clone(),
        name: team_name(&raw),
        playoff_seed: raw.playoff_seed,
        points: raw.points,
        waiver_rank: raw.waiver_rank,
        record,
        owners,
        roster,
        raw,
    })
}

fn record(raw: Option<&payload::Record>) -> Record {
    let Some(o) = raw.and_then(|r| r.overall.as_ref()) else {
        return Record {
            wins: None,
            losses: None,
            ties: None,
            points_for: None,
            points_against: None,
        };
    };
    Record {
        wins: o.wins,
        losses: o.losses,
        ties: o.ties,
        points_for: o.points_for,
        points_against: o.points_against,
    }
}

fn roster_entries(roster: Option<&payload::Roster>) -> Result<Vec<RosterEntry>, Error> {
    let Some(roster) = roster else {
        return Ok(Vec::new());
    };
    let mut out = Vec::with_capacity(roster.entries.len());
    for e in &roster.entries {
        match roster_entry(e) {
            Ok(row) => out.push(row),
            Err(_) => continue,
        }
    }
    Ok(out)
}

fn roster_entry(raw: &payload::RosterEntry) -> Result<RosterEntry, Error> {
    let ppe = raw
        .player_pool_entry
        .as_ref()
        .ok_or_else(|| Error::decode("roster entry missing playerPoolEntry"))?;
    let player = match ppe.player.clone() {
        Some(p) => {
            let mut player = player_from_payload(p)?;
            if let Some(id) = ppe.id {
                player.id = id;
            }
            player
        }
        None => {
            let id = require(raw.player_id, "roster entry.playerId")?;
            empty_player(id)
        }
    };
    Ok(RosterEntry {
        lineup_slot: raw.lineup_slot_id.map(LineupSlot::from_espn),
        player,
        acquisition_type: raw.acquisition_type.clone(),
    })
}

fn empty_player(id: i64) -> Player {
    Player {
        id,
        first_name: SmolStr::new_static(""),
        last_name: SmolStr::new_static(""),
        full_name: SmolStr::new_static(""),
        position: None,
        nfl_team: None,
        eligible_slots: smallvec::SmallVec::new(),
        injury_status: None,
        injured: None,
        percent_owned: None,
        percent_started: None,
        status: None,
        on_team_id: None,
        stats: Vec::new(),
        raw: payload::Player {
            id: Some(id),
            ..Default::default()
        },
    }
}

pub(crate) fn rosters_from_payload(league: payload::League) -> Result<Vec<TeamRoster>, Error> {
    let mut out = Vec::with_capacity(league.teams.len());
    for t in league.teams {
        let team_id = match t.id {
            Some(id) => id,
            None => continue,
        };
        let entries = roster_entries(t.roster.as_ref())?;
        out.push(TeamRoster { team_id, entries });
    }
    Ok(out)
}
