use std::collections::BTreeMap;

use crate::de;
use crate::error::Error;
use crate::models::league::{
    AcquisitionSettings, Division, League, LeagueStatus, MatchupPeriod, RosterSlotCount,
    ScheduleSettings, ScoringItem, TradeSettings,
};
use crate::payload;
use crate::position::LineupSlot;
use crate::stats::Stat;
use crate::wire::draft::draft_from_payload;
use crate::wire::{millis_to_utc, require};
use serde_json::Value;

pub(crate) fn league_from_payload(raw: payload::League) -> Result<League, Error> {
    let id = require(raw.id, "league.id")?;
    let season = require(raw.season_id, "league.seasonId")?;
    let settings = raw
        .settings
        .as_ref()
        .ok_or_else(|| Error::decode("league missing settings"))?;
    let status_raw = raw
        .status
        .as_ref()
        .ok_or_else(|| Error::decode("league missing status"))?;
    let status = status(status_raw)?;
    let scoring_items = scoring_items(settings);
    let roster_slots = roster_slots(settings);
    let schedule = schedule_settings(settings)?;
    let acquisition = acquisition_settings(settings);
    let trade = trade_settings(settings)?;
    let draft = draft_from_payload(&raw)?;
    let playoff_matchup_periods = playoff_weeks(&schedule, status.final_scoring_period)?;
    Ok(League {
        id,
        season,
        name: settings.name.clone(),
        size: require(settings.size, "settings.size")?,
        is_public: settings.is_public,
        scoring_period_id: raw.scoring_period_id,
        status,
        scoring_items,
        roster_slots,
        schedule,
        acquisition,
        trade,
        draft,
        playoff_matchup_periods,
        raw,
    })
}

fn status(raw: &payload::LeagueStatus) -> Result<LeagueStatus, Error> {
    Ok(LeagueStatus {
        current_matchup_period: raw.current_matchup_period,
        final_scoring_period: require(raw.final_scoring_period, "status.finalScoringPeriod")?,
        first_scoring_period: raw.first_scoring_period,
        latest_scoring_period: raw.latest_scoring_period,
        is_active: raw.is_active,
        is_expired: raw.is_expired,
        teams_joined: raw.teams_joined,
        previous_seasons: raw.previous_seasons.clone(),
    })
}

fn scoring_items(settings: &payload::LeagueSettings) -> Vec<ScoringItem> {
    let Some(scoring) = &settings.scoring_settings else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in &scoring.scoring_items {
        let Some(stat_id) = item.stat_id else {
            continue;
        };
        let mut points_overrides = BTreeMap::new();
        for (k, v) in &item.points_overrides {
            if let Ok(n) = de::value_f64(v) {
                points_overrides.insert(*k, n);
            }
        }
        out.push(ScoringItem {
            stat_id,
            stat: Stat::from_espn(stat_id),
            points: item.points,
            points_overrides,
            is_reverse_item: item.is_reverse_item,
        });
    }
    out
}

fn roster_slots(settings: &payload::LeagueSettings) -> Vec<RosterSlotCount> {
    let Some(roster) = &settings.roster_settings else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (id, val) in &roster.lineup_slot_counts {
        let Ok(count) = de::value_i64(val) else {
            continue;
        };
        if count > 0 {
            if let Ok(count) = u32::try_from(count) {
                out.push(RosterSlotCount {
                    slot: LineupSlot::from_espn(*id),
                    count,
                });
            }
        }
    }
    out
}

fn schedule_settings(settings: &payload::LeagueSettings) -> Result<ScheduleSettings, Error> {
    let Some(sched) = &settings.schedule_settings else {
        return Ok(ScheduleSettings {
            matchup_period_count: None,
            matchup_period_length: None,
            playoff_matchup_period_length: None,
            playoff_team_count: None,
            divisions: Vec::new(),
            matchup_periods: BTreeMap::new(),
        });
    };
    let mut divisions = Vec::new();
    for d in &sched.divisions {
        divisions.push(Division {
            id: d.id,
            name: d.name.clone(),
            size: d.size,
        });
    }
    let mut matchup_periods = BTreeMap::new();
    for (id, val) in &sched.matchup_periods {
        let scoring_periods = match val {
            Value::Array(items) => {
                let mut weeks = Vec::new();
                for v in items {
                    if let Ok(n) = de::value_i64(v) {
                        if let Ok(w) = u16::try_from(n) {
                            weeks.push(w);
                        }
                    }
                }
                weeks
            }
            _ => continue,
        };
        matchup_periods.insert(
            *id,
            MatchupPeriod {
                id: *id,
                scoring_periods,
            },
        );
    }
    Ok(ScheduleSettings {
        matchup_period_count: sched.matchup_period_count,
        matchup_period_length: sched.matchup_period_length,
        playoff_matchup_period_length: sched.playoff_matchup_period_length,
        playoff_team_count: sched.playoff_team_count,
        divisions,
        matchup_periods,
    })
}

/// Playoff weeks: count `matchupPeriods` keys `> matchupPeriodCount`.
/// Else `(finalScoringPeriod - regular weeks) / playoff length`.
/// Empty `{}` is absent. Playoff length 0 is Decode.
pub(crate) fn playoff_weeks(
    schedule: &ScheduleSettings,
    final_scoring_period: u16,
) -> Result<Option<u32>, Error> {
    if schedule.matchup_periods.is_empty() {
        return Ok(None);
    }
    let count = i64::from(require(
        schedule.matchup_period_count,
        "scheduleSettings.matchupPeriodCount",
    )?);
    let extra = schedule
        .matchup_periods
        .keys()
        .filter(|k| **k > count)
        .count();
    if extra > 0 {
        return Ok(Some(u32::try_from(extra).unwrap_or(u32::MAX)));
    }
    let length = require(
        schedule.playoff_matchup_period_length,
        "scheduleSettings.playoffMatchupPeriodLength",
    )?;
    if length == 0 {
        return Err(Error::decode(
            "playoffMatchupPeriodLength is 0 and matchupPeriods has no keys > matchupPeriodCount",
        ));
    }
    let period_length = require(
        schedule.matchup_period_length,
        "scheduleSettings.matchupPeriodLength",
    )?;
    if period_length == 0 {
        return Err(Error::decode("matchupPeriodLength is 0"));
    }
    let regular = u32::try_from(count)
        .map_err(|_| Error::decode("matchupPeriodCount is negative"))?
        .checked_mul(u32::from(period_length))
        .ok_or_else(|| Error::decode("regular scoring periods overflow"))?;
    let final_sp = u32::from(final_scoring_period);
    if final_sp < regular {
        return Err(Error::decode(
            "finalScoringPeriod is before the regular season",
        ));
    }
    Ok(Some((final_sp - regular) / u32::from(length)))
}

fn acquisition_settings(settings: &payload::LeagueSettings) -> AcquisitionSettings {
    let Some(acq) = &settings.acquisition_settings else {
        return AcquisitionSettings {
            acquisition_type: None,
            is_using_acquisition_budget: None,
            acquisition_budget: None,
            minimum_bid: None,
            waiver_hours: None,
        };
    };
    AcquisitionSettings {
        acquisition_type: acq.acquisition_type.clone(),
        is_using_acquisition_budget: acq.is_using_acquisition_budget,
        acquisition_budget: acq.acquisition_budget,
        minimum_bid: acq.minimum_bid,
        waiver_hours: acq.waiver_hours,
    }
}

fn trade_settings(settings: &payload::LeagueSettings) -> Result<TradeSettings, Error> {
    let Some(trade) = &settings.trade_settings else {
        return Ok(TradeSettings {
            deadline: None,
            max: None,
            revision_hours: None,
            veto_votes_required: None,
        });
    };
    let deadline = match trade.deadline_date {
        None | Some(0) => None,
        Some(ms) => Some(millis_to_utc(ms)?),
    };
    Ok(TradeSettings {
        deadline,
        max: trade.max,
        revision_hours: trade.revision_hours,
        veto_votes_required: trade.veto_votes_required,
    })
}
