use espn_sdk::{
    ActivityParams, BoxscoreParams, Client, DraftParams, FreeAgentsParams, LeagueParams,
    MessageBoardParams, NflScoreboardParams, PlayerCardParams, PlayersParams, ProScheduleParams,
    ProTeamsParams, ProjectionsParams, RosterParams, ScoreboardParams, TeamsParams,
    TransactionsParams,
};
use serde_json::{json, Value};

use crate::{App, CallError};

fn u16_param(params: &Value, name: &str, default: Option<u16>) -> Result<u16, CallError> {
    match params.get(name) {
        None => default.ok_or_else(|| CallError::BadParam(format!("missing {name}"))),
        Some(Value::Number(n)) => n
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .ok_or_else(|| CallError::BadParam(format!("{name} is not a u16"))),
        Some(Value::String(s)) => s
            .parse()
            .map_err(|_| CallError::BadParam(format!("{name} is not a u16"))),
        _ => Err(CallError::BadParam(format!("{name} is not a u16"))),
    }
}

fn u32_param(params: &Value, name: &str) -> Result<u32, CallError> {
    match params.get(name) {
        None => Err(CallError::BadParam(format!("missing {name}"))),
        Some(Value::Number(n)) => n
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| CallError::BadParam(format!("{name} is not a u32"))),
        Some(Value::String(s)) => s
            .parse()
            .map_err(|_| CallError::BadParam(format!("{name} is not a u32"))),
        _ => Err(CallError::BadParam(format!("{name} is not a u32"))),
    }
}

fn i64_param(params: &Value, name: &str) -> Result<i64, CallError> {
    match params.get(name) {
        None => Err(CallError::BadParam(format!("missing {name}"))),
        Some(Value::Number(n)) => n
            .as_i64()
            .ok_or_else(|| CallError::BadParam(format!("{name} is not an i64"))),
        Some(Value::String(s)) => s
            .parse()
            .map_err(|_| CallError::BadParam(format!("{name} is not an i64"))),
        _ => Err(CallError::BadParam(format!("{name} is not an i64"))),
    }
}

fn authed(app: &App) -> Result<&Client, CallError> {
    app.client.as_ref().ok_or(CallError::NeedsCookies)
}

fn league_client(app: &App) -> Result<&Client, CallError> {
    if app.league_id.is_none() {
        return Err(CallError::NeedsLeague);
    }
    authed(app)
}

pub(crate) async fn dispatch(app: &App, method: &str, params: &Value) -> Result<Value, CallError> {
    let season = u16_param(params, "season", Some(app.season))?;
    match method {
        "league" => {
            let league = league_client(app)?
                .league(LeagueParams::new(season))
                .await?;
            Ok(json!({
                "summary": {
                    "id": league.id,
                    "name": league.name,
                    "season": league.season,
                    "size": league.size,
                    "scoring_period_id": league.scoring_period_id,
                    "final_scoring_period": league.status.final_scoring_period,
                    "playoff_matchup_periods": league.playoff_matchup_periods,
                    "draft_picks": league.draft.picks.len(),
                },
                "raw": league.raw,
            }))
        }
        "teams" => {
            let teams = league_client(app)?.teams(TeamsParams::new(season)).await?;
            Ok(json!({
                "summary": {
                    "count": teams.len(),
                    "teams": teams.iter().map(|t| json!({
                        "id": t.id,
                        "abbrev": t.abbrev,
                        "name": t.name,
                        "waiver_rank": t.waiver_rank,
                        "points": t.points,
                    })).collect::<Vec<_>>(),
                },
                "raw": teams.iter().map(|t| &t.raw).collect::<Vec<_>>(),
            }))
        }
        "roster_for_week" => {
            let week = u16_param(params, "scoring_period", None)?;
            let rosters = league_client(app)?
                .roster_for_week(RosterParams::new(season, week))
                .await?;
            Ok(json!({
                "summary": {
                    "count": rosters.len(),
                    "entries": rosters.iter().map(|r| r.entries.len()).sum::<usize>(),
                },
                "raw": rosters.iter().map(|r| json!({
                    "team_id": r.team_id,
                    "entries": r.entries.iter().map(|e| json!({
                        "lineup_slot": e.lineup_slot,
                        "acquisition_type": e.acquisition_type,
                        "player": e.player.raw,
                    })).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            }))
        }
        "scoreboard" => {
            let week = u16_param(params, "scoring_period", None)?;
            let board = league_client(app)?
                .scoreboard(ScoreboardParams::new(season, week))
                .await?;
            Ok(json!({
                "summary": {
                    "count": board.len(),
                    "matchups": board.iter().map(|m| json!({
                        "id": m.id,
                        "matchup_period": m.matchup_period,
                        "home": m.home.as_ref().map(|s| json!({"team_id": s.team_id, "points": s.points})),
                        "away": m.away.as_ref().map(|s| json!({"team_id": s.team_id, "points": s.points})),
                        "winner": m.winner,
                    })).collect::<Vec<_>>(),
                },
                "raw": board.iter().map(|m| &m.raw).collect::<Vec<_>>(),
            }))
        }
        "boxscores" => {
            let week = u16_param(params, "scoring_period", None)?;
            let boxes = league_client(app)?
                .boxscores(BoxscoreParams::new(season, week))
                .await?;
            Ok(json!({
                "summary": {
                    "count": boxes.len(),
                },
                "raw": boxes.iter().map(|b| &b.raw).collect::<Vec<_>>(),
            }))
        }
        "draft" => {
            let draft = league_client(app)?.draft(DraftParams::new(season)).await?;
            Ok(json!({
                "summary": {
                    "drafted": draft.drafted,
                    "in_progress": draft.in_progress,
                    "draft_type": draft.draft_type,
                    "picks": draft.picks.len(),
                },
                "raw": draft.raw,
            }))
        }
        "players" => {
            let week = u16_param(params, "scoring_period", None)?;
            let players = league_client(app)?
                .players(PlayersParams::new(season, week))
                .await?;
            Ok(players_json(&players))
        }
        "free_agents" => {
            let week = u16_param(params, "scoring_period", None)?;
            let players = league_client(app)?
                .free_agents(FreeAgentsParams::new(season, week))
                .await?;
            Ok(players_json(&players))
        }
        "projections" => {
            let week = u16_param(params, "scoring_period", None)?;
            let projs = league_client(app)?
                .projections(ProjectionsParams::new(season, week))
                .await?;
            Ok(json!({
                "summary": { "count": projs.len() },
                "raw": projs.iter().map(|p| json!({
                    "scoring_period": p.scoring_period,
                    "applied_total": p.applied_total,
                    "player": p.player.raw,
                })).collect::<Vec<_>>(),
            }))
        }
        "player_card" => {
            let week = u16_param(params, "scoring_period", None)?;
            let player_id = i64_param(params, "player_id")?;
            let card = league_client(app)?
                .player_card(PlayerCardParams::new(season, player_id, week))
                .await?;
            Ok(json!({
                "summary": {
                    "id": card.player.id,
                    "name": card.player.full_name,
                    "applied_stat_total": card.applied_stat_total,
                },
                "raw": card.player.raw,
            }))
        }
        "transactions" => {
            let start = u16_param(params, "start_scoring_period", None)?;
            let end = u16_param(params, "end_scoring_period", None)?;
            let txns = league_client(app)?
                .transactions(TransactionsParams::new(season, start, end))
                .await?;
            Ok(json!({
                "summary": { "count": txns.len() },
                "raw": txns.iter().map(|t| &t.raw).collect::<Vec<_>>(),
            }))
        }
        "recent_activity" => {
            let limit = params
                .get("limit")
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok());
            let mut p = ActivityParams::new(season);
            if let Some(limit) = limit {
                p = p.limit(limit);
            }
            let topics = league_client(app)?.recent_activity(p).await?;
            Ok(json!({
                "summary": { "count": topics.len() },
                "raw": topics.iter().map(|t| &t.raw).collect::<Vec<_>>(),
            }))
        }
        "message_board" => {
            let topics = league_client(app)?
                .message_board(MessageBoardParams::new(season))
                .await?;
            Ok(json!({
                "summary": { "count": topics.len() },
                "raw": topics.iter().map(|t| &t.raw).collect::<Vec<_>>(),
            }))
        }
        "pro_teams" => {
            let teams = app.public.pro_teams(ProTeamsParams::new(season)).await?;
            Ok(json!({
                "summary": {
                    "count": teams.len(),
                    "team_28": teams.iter().find(|t| t.espn_id == 28).map(|t| t.abbrev.clone()),
                },
                "raw": teams.iter().map(|t| &t.raw).collect::<Vec<_>>(),
            }))
        }
        "pro_schedule" => {
            let sched = app
                .public
                .pro_schedule(ProScheduleParams::new(season))
                .await?;
            Ok(json!({
                "summary": {
                    "season": sched.season,
                    "teams": sched.teams.len(),
                    "games": sched.games.len(),
                },
                "raw": sched.raw,
            }))
        }
        "nfl_scoreboard" => {
            let start = u32_param(params, "start")?;
            let end = u32_param(params, "end")?;
            let board = app
                .public
                .nfl_scoreboard(NflScoreboardParams::new(start, end)?)
                .await?;
            Ok(json!({
                "summary": {
                    "window": format!("{}-{}", board.start, board.end),
                    "games": board.games.len(),
                },
                "raw": board.raw,
            }))
        }
        _ => Err(CallError::UnknownMethod),
    }
}

fn players_json(players: &[espn_sdk::Player]) -> Value {
    json!({
        "summary": {
            "count": players.len(),
            "sample": players.iter().take(8).map(|p| json!({
                "id": p.id,
                "name": p.full_name,
                "position": p.position,
                "nfl_team": p.nfl_team,
            })).collect::<Vec<_>>(),
        },
        "raw": players.iter().map(|p| &p.raw).collect::<Vec<_>>(),
    })
}
