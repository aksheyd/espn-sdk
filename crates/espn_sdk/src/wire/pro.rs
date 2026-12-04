use std::collections::HashSet;

use crate::de;
use crate::error::Error;
use crate::models::pro::{ProGame, ProSchedule, ProTeam};
use crate::nfl_team::NflTeam;
use crate::payload;
use crate::wire::{millis_to_utc, require};

pub(crate) fn pro_teams_from_payload(season: payload::SeasonBody) -> Result<Vec<ProTeam>, Error> {
    let mut out = Vec::new();
    for t in season.settings.map(|s| s.pro_teams).unwrap_or_default() {
        match pro_team(t) {
            Ok(row) => out.push(row),
            Err(_) => continue,
        }
    }
    Ok(out)
}

pub(crate) fn pro_schedule_from_payload(
    raw: payload::SeasonBody,
    season: u16,
) -> Result<ProSchedule, Error> {
    let teams_raw = raw
        .settings
        .as_ref()
        .map(|s| s.pro_teams.clone())
        .unwrap_or_default();
    let mut teams = Vec::with_capacity(teams_raw.len());
    let mut games = Vec::new();
    let mut seen = HashSet::new();
    for t in teams_raw {
        let games_by_period = t.pro_games_by_scoring_period.clone();
        match pro_team(t) {
            Ok(row) => teams.push(row),
            Err(_) => continue,
        }
        for (_period, val) in games_by_period {
            let Some(items) = val.as_array() else {
                continue;
            };
            for g in items {
                let Ok(game_raw) = de::from_value::<payload::ProGame>(g, "pro game") else {
                    continue;
                };
                let Ok(game) = pro_game(game_raw) else {
                    continue;
                };
                if seen.insert(game.id) {
                    games.push(game);
                }
            }
        }
    }
    games.sort_by_key(|g| (g.scoring_period, g.id));
    Ok(ProSchedule {
        season,
        teams,
        games,
        raw,
    })
}

fn pro_team(raw: payload::ProTeam) -> Result<ProTeam, Error> {
    let espn_id = require(raw.id, "proTeam.id")?;
    let team = NflTeam::from_espn(espn_id);
    Ok(ProTeam {
        team,
        espn_id,
        abbrev: raw.display_abbrev(),
        location: raw.location.clone(),
        name: raw.name.clone(),
        bye_week: raw.bye_week.filter(|n| *n > 0),
        raw,
    })
}

fn pro_game(raw: payload::ProGame) -> Result<ProGame, Error> {
    let id = require(raw.id, "pro game.id")?;
    let start_ms = require(raw.date, "pro game.date")?;
    let start = millis_to_utc(start_ms)?;
    Ok(ProGame {
        id,
        scoring_period: raw.scoring_period_id,
        start,
        home: raw.home_pro_team_id.and_then(NflTeam::from_espn),
        away: raw.away_pro_team_id.and_then(NflTeam::from_espn),
        start_time_tbd: raw.start_time_tbd,
        raw,
    })
}
