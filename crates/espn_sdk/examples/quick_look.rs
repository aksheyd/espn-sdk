use std::env;
use std::process::ExitCode;

use espn_sdk::{Client, NflScoreboardParams, TeamsParams};

fn var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.trim().is_empty())
}

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(1)
        }
    }
}

async fn run() -> Result<(), String> {
    let window = NflScoreboardParams::new(20251130, 20251201).map_err(|e| e.to_string())?;
    let board = Client::public()
        .map_err(|e| e.to_string())?
        .nfl_scoreboard(window)
        .await
        .map_err(|e| format!("nfl scoreboard: {e}"))?;
    println!("Rust: {} NFL games", board.games.len());

    let Some(league_id) = var("ESPN_LEAGUE_ID") else {
        println!("Rust: league skipped, ESPN_LEAGUE_ID is not set");
        return Ok(());
    };
    let league_id: u32 = league_id
        .trim()
        .parse()
        .map_err(|_| "ESPN_LEAGUE_ID is not a number".to_owned())?;
    let season = var("ESPN_SEASON")
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(2026);
    let mut client = Client::new(league_id).map_err(|e| e.to_string())?;
    if let (Some(espn_s2), Some(swid)) = (var("ESPN_S2"), var("ESPN_SWID")) {
        client = client
            .with_cookies(&espn_s2, &swid)
            .map_err(|e| e.to_string())?;
    }
    let teams = client
        .teams(TeamsParams::new(season))
        .await
        .map_err(|e| format!("league teams: {e}"))?;
    println!("Rust: {} league teams", teams.len());
    for team in teams {
        println!(
            "  {} {}-{}",
            team.name,
            team.record.wins.unwrap_or(0),
            team.record.losses.unwrap_or(0)
        );
    }
    Ok(())
}
