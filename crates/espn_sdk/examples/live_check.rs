use std::process::ExitCode;
use std::time::Duration;

use espn_sdk::{
    ActivityParams, BoxscoreParams, Client, DraftParams, Error, FreeAgentsParams, GameStateParams,
    LeagueParams, MatchupParams, MessageBoardParams, NflScoreboardParams, PlayerCardParams,
    PlayersParams, ProScheduleParams, ProTeamsParams, ProjectionsParams, RosterParams,
    ScoreboardParams, SeasonParams, StandingsParams, TeamsParams, TransactionsParams,
};

const PAUSE: Duration = Duration::from_millis(750);

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => code,
    }
}

async fn run() -> Result<(), ExitCode> {
    let public = Client::public().map_err(|_| ExitCode::from(1))?;
    check("pro_teams", || async {
        public.pro_teams_body(ProTeamsParams::new(2025)).await
    })
    .await?;
    check("pro_schedule", || async {
        public.pro_schedule_body(ProScheduleParams::new(2025)).await
    })
    .await?;
    let window = NflScoreboardParams::new(20251130, 20251201).map_err(|_| ExitCode::from(1))?;
    check("nfl_scoreboard", || async {
        public.nfl_scoreboard_body(window).await
    })
    .await?;
    let season: u16 = std::env::var("ESPN_SEASON")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    check("game_state", || async {
        public.game_state_body(GameStateParams::new(season)).await
    })
    .await?;
    check("players_wl", || async {
        public.players_wl_body(SeasonParams::new(season)).await
    })
    .await?;

    let league_id = required("ESPN_LEAGUE_ID")?;
    let espn_s2 = required("ESPN_S2")?;
    let swid = required("ESPN_SWID")?;
    let league_id: u32 = league_id.parse().map_err(|_| ExitCode::from(2))?;
    let client = Client::new(league_id)
        .and_then(|c| c.with_cookies(&espn_s2, &swid))
        .map_err(|_| ExitCode::from(2))?;
    drop((espn_s2, swid));

    check("league", || async {
        client.league_body(LeagueParams::new(season)).await
    })
    .await?;
    check("teams", || async {
        client.teams_body(TeamsParams::new(season)).await
    })
    .await?;
    let week = 1;
    check("roster", || async {
        client.roster_body(RosterParams::new(season, week)).await
    })
    .await?;
    check("scoreboard", || async {
        client
            .scoreboard_body(ScoreboardParams::new(season, week))
            .await
    })
    .await?;
    check("boxscores", || async {
        client
            .boxscore_body(BoxscoreParams::new(season, week))
            .await
    })
    .await?;
    check("draft", || async {
        client.draft_body(DraftParams::new(season)).await
    })
    .await?;
    check("players", || async {
        client
            .players_body(PlayersParams::new(season, week), 0)
            .await
    })
    .await?;
    check("free_agents", || async {
        client
            .free_agents_body(FreeAgentsParams::new(season, week), 0)
            .await
    })
    .await?;
    check("projections", || async {
        client
            .projections_body(ProjectionsParams::new(season, week), 0)
            .await
    })
    .await?;
    check("player_card", || async {
        client
            .player_card_body(PlayerCardParams::new(season, 3139477, week))
            .await
    })
    .await?;
    check("transactions", || async {
        client
            .transactions_body(TransactionsParams::new(season, week, week), week)
            .await
    })
    .await?;
    check("recent_activity", || async {
        client.activity_body(ActivityParams::new(season)).await
    })
    .await?;
    check("message_board", || async {
        client
            .message_board_body(MessageBoardParams::new(season))
            .await
    })
    .await?;
    check("communication_index", || async {
        client
            .communication_index_body(SeasonParams::new(season))
            .await
    })
    .await?;
    check("matchup", || async {
        client.matchup_body(MatchupParams::new(season, week)).await
    })
    .await?;
    check("current_scoreboard", || async {
        client
            .current_scoreboard_body(SeasonParams::new(season))
            .await
    })
    .await?;
    check("standings", || async {
        client.standings_body(StandingsParams::new(season)).await
    })
    .await?;
    check("live_scoring", || async {
        client.live_scoring_body(SeasonParams::new(season)).await
    })
    .await?;
    check("pending_transactions", || async {
        client
            .pending_transactions_body(SeasonParams::new(season))
            .await
    })
    .await?;
    check("positional_ratings", || async {
        client
            .positional_ratings_body(SeasonParams::new(season))
            .await
    })
    .await?;
    check("top_performers", || async {
        client.top_performers_body(SeasonParams::new(season)).await
    })
    .await?;
    check("history_standings", || async {
        client.history_standings_body().await
    })
    .await?;
    Ok(())
}

async fn check<T, F, Fut>(name: &str, mut call: F) -> Result<(), ExitCode>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T, Error>>,
{
    tokio::time::sleep(PAUSE).await;
    let mut result = call().await;
    if matches!(result, Err(Error::Request)) {
        tokio::time::sleep(PAUSE).await;
        result = call().await;
    }
    match result {
        Ok(_) => {
            println!("{name}\tok");
            Ok(())
        }
        Err(err) => {
            eprintln!("{name}\t{err}");
            Err(ExitCode::from(1))
        }
    }
}

fn required(name: &str) -> Result<String, ExitCode> {
    match std::env::var(name) {
        Ok(value) if !value.is_empty() => Ok(value),
        _ => {
            eprintln!("{name} is missing");
            Err(ExitCode::from(2))
        }
    }
}
