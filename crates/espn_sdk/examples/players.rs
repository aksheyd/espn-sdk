//! Live pro teams and kona players for a season. No cookies.
//!
//! `players` is a league-scoped kona view. Pass `ESPN_LEAGUE_ID` for a public
//! league, or the example uses 123456.

use std::env;
use std::process::ExitCode;

use espn_sdk::{Client, PlayersParams, ProTeamsParams};

#[tokio::main]
async fn main() -> ExitCode {
    let season: u16 = env::var("ESPN_SEASON")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    let league_id: u32 = env::var("ESPN_LEAGUE_ID")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(123456);

    let public = match Client::public() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("client: {e}");
            return ExitCode::from(1);
        }
    };
    match public.pro_teams(ProTeamsParams::new(season)).await {
        Ok(teams) => {
            println!("pro_team_count\t{}", teams.len());
            for t in &teams {
                if t.espn_id == 28 {
                    println!("team_28_abbrev\t{}", t.abbrev);
                }
            }
        }
        Err(e) => {
            eprintln!("pro_teams: {e}");
            return ExitCode::from(1);
        }
    }

    let client = match Client::new(league_id) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("client: {e}");
            return ExitCode::from(1);
        }
    };
    match client.players(PlayersParams::new(season, 1)).await {
        Ok(players) => {
            println!("player_count\t{}", players.len());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("players: {e}");
            ExitCode::from(1)
        }
    }
}
