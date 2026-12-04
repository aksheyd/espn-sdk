use serde_json::{Map, Value};

use crate::de;
use crate::error::Error;
use crate::generated::paging;
use crate::generated::urls;
use crate::models::nfl::{NflCompetitor, NflGame, NflGameStatus, NflOdds, NflScoreboard};
use crate::payload;
use crate::wire::parse_utc;

pub(crate) fn scoreboard_from_payload(
    raw: payload::NflScoreboard,
    start: u32,
    end: u32,
) -> Result<NflScoreboard, Error> {
    let mut games = Vec::with_capacity(raw.events.len());
    for ev in &raw.events {
        match game(ev) {
            Ok(g) => games.push(g),
            Err(_) => continue,
        }
    }
    Ok(NflScoreboard {
        start,
        end,
        games,
        raw,
    })
}

fn game(raw: &payload::NflEvent) -> Result<NflGame, Error> {
    let id = crate::wire::require(raw.id.clone(), "nfl event.id")?;
    let start_raw = raw
        .date
        .as_deref()
        .ok_or_else(|| Error::decode("nfl event missing date"))?;
    let start = parse_utc(start_raw)?;
    let status = status_of(raw);
    let mut home = None;
    let mut away = None;
    for c in &raw.competitors {
        match competitor(c) {
            Ok(comp) if comp.home => home = Some(comp),
            Ok(comp) => away = Some(comp),
            Err(_) => continue,
        }
    }
    Ok(NflGame {
        id,
        start,
        status,
        summary: raw.summary.clone(),
        home,
        away,
        odds: odds_of(raw)?,
        venue: raw.venue.as_ref().and_then(|v| v.full_name.clone()),
        raw: raw.clone(),
    })
}

fn status_of(raw: &payload::NflEvent) -> NflGameStatus {
    if let Some(s) = raw.status.as_deref() {
        return NflGameStatus::from_espn(s);
    }
    if let Some(state) = raw
        .full_status
        .as_ref()
        .and_then(|f| f.r#type.as_ref())
        .and_then(|t| t.state.as_deref())
    {
        return NflGameStatus::from_espn(state);
    }
    NflGameStatus::Unknown
}

fn competitor(raw: &payload::NflCompetitor) -> Result<NflCompetitor, Error> {
    let team = raw.team();
    let abbrev = crate::nfl_team::abbrev_from_wire(team, raw.abbreviation.as_deref());
    let score = raw
        .score
        .ok_or_else(|| Error::decode("competitor missing score"))?;
    Ok(NflCompetitor {
        team,
        abbrev,
        name: raw.name.clone(),
        home: raw.home_away.as_deref() == Some(paging::HOME_AWAY_HOME),
        score,
        winner: raw.winner,
        record: raw.record.clone(),
    })
}

fn odds_of(raw: &payload::NflEvent) -> Result<NflOdds, Error> {
    if let Some(first) = raw.pickcenter.first().and_then(Value::as_object) {
        if let Some(odds) = market(first)? {
            return Ok(odds);
        }
    }
    // `odds` on this endpoint is often an empty array. Prefer pickcenter.
    for item in &raw.odds {
        if let Some(spread) = item.spread {
            return Ok(NflOdds::Market {
                spread,
                over_under: item.over_under,
                home_moneyline: None,
                away_moneyline: None,
            });
        }
    }
    Ok(NflOdds::Absent)
}

fn market(map: &Map<String, Value>) -> Result<Option<NflOdds>, Error> {
    let Some(spread) = map.get(urls::ODDS_SPREAD) else {
        return Ok(None);
    };
    if spread.is_null() {
        return Ok(None);
    }
    let spread = de::value_f64(spread).map_err(Error::decode)?;
    let over_under = match map.get(urls::ODDS_OVER_UNDER) {
        None | Some(Value::Null) => None,
        Some(v) => Some(de::value_f64(v).map_err(Error::decode)?),
    };
    Ok(Some(NflOdds::Market {
        spread,
        over_under,
        home_moneyline: moneyline(map, urls::ODDS_HOME_TEAM)?,
        away_moneyline: moneyline(map, urls::ODDS_AWAY_TEAM)?,
    }))
}

fn moneyline(map: &Map<String, Value>, key: &str) -> Result<Option<i32>, Error> {
    let Some(side) = map.get(key).and_then(Value::as_object) else {
        return Ok(None);
    };
    match side.get(urls::ODDS_MONEY_LINE) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => {
            let n = de::value_f64(v).map_err(Error::decode)?;
            Ok(Some(n as i32))
        }
    }
}
