//! Live league read. Loads `ESPN_LEAGUE_ID`, `ESPN_S2`, and `ESPN_SWID` from
//! the environment. Exits 2 if any is unset. Never prints cookie values.

use std::env;
use std::process::ExitCode;

use espn_sdk::{
    BoxscoreParams, Client, DraftParams, FreeAgentsParams, LeagueParams, ProjectionsParams,
    TeamsParams, TransactionsParams,
};

fn required(name: &str) -> Result<String, ExitCode> {
    match env::var(name) {
        Ok(v) if !v.is_empty() => Ok(v),
        _ => Err(ExitCode::from(2)),
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => code,
    }
}

async fn run() -> Result<(), ExitCode> {
    let league_id = required("ESPN_LEAGUE_ID")?;
    let espn_s2 = required("ESPN_S2")?;
    let swid = required("ESPN_SWID")?;
    let league_id: u32 = league_id.parse().map_err(|_| ExitCode::from(2))?;
    let season: u16 = env::var("ESPN_SEASON")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);

    let client = Client::new(league_id)
        .and_then(|c| c.with_cookies(&espn_s2, &swid))
        .map_err(|_| ExitCode::from(2))?;
    drop((espn_s2, swid));

    let league = client
        .league(LeagueParams::new(season))
        .await
        .map_err(|e| {
            eprintln!("league: {e}");
            ExitCode::from(1)
        })?;
    let teams = client.teams(TeamsParams::new(season)).await.map_err(|e| {
        eprintln!("teams: {e}");
        ExitCode::from(1)
    })?;
    let week = league
        .status
        .current_matchup_period
        .or(league.scoring_period_id)
        .ok_or_else(|| {
            eprintln!("league has no currentMatchupPeriod or scoringPeriodId");
            ExitCode::from(1)
        })?;
    let boxes = client
        .boxscores(BoxscoreParams::new(season, week))
        .await
        .map_err(|e| {
            eprintln!("boxscores: {e}");
            ExitCode::from(1)
        })?;
    let draft = client.draft(DraftParams::new(season)).await.map_err(|e| {
        eprintln!("draft: {e}");
        ExitCode::from(1)
    })?;
    let free_agents = client
        .free_agents(FreeAgentsParams::new(season, week))
        .await
        .map_err(|e| {
            eprintln!("free_agents: {e}");
            ExitCode::from(1)
        })?;
    let txns = client
        .transactions(TransactionsParams::new(season, 1, week))
        .await
        .map_err(|e| {
            eprintln!("transactions: {e}");
            ExitCode::from(1)
        })?;
    let projections = client
        .projections(ProjectionsParams::new(season, week))
        .await
        .map_err(|e| {
            eprintln!("projections: {e}");
            ExitCode::from(1)
        })?;

    println!("league_name\t{}", league.name);
    println!("size\t{}", league.size);
    println!("team_count\t{}", teams.len());
    println!("boxscore_count\t{}", boxes.len());
    println!("draft_pick_count\t{}", draft.picks.len());
    println!("free_agent_count\t{}", free_agents.len());
    println!("transaction_count\t{}", txns.len());
    println!("projection_count\t{}", projections.len());
    Ok(())
}
