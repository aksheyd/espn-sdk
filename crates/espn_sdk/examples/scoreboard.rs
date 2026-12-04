//! Live NFL scoreboard for a known YYYYMMDD window. No cookies.

use std::env;
use std::process::ExitCode;

use espn_sdk::{Client, NflScoreboardParams};

#[tokio::main]
async fn main() -> ExitCode {
    let start: u32 = env::var("ESPN_NFL_START")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(20251130);
    let end: u32 = env::var("ESPN_NFL_END")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(20251201);
    let params = match NflScoreboardParams::new(start, end) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let client = match Client::public() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    match client.nfl_scoreboard(params).await {
        Ok(board) => {
            println!("window\t{}-{}", board.start, board.end);
            println!("game_count\t{}", board.games.len());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}
