use std::process::ExitCode;
use std::time::Duration;

use espn_sdk::{
    ActivityParams, BoxscoreParams, Client, DraftParams, Error, FreeAgentsParams, GameStateParams,
    LeagueParams, LineupSlot, MatchupParams, MessageBoardParams, NflScoreboardParams, Player,
    PlayerCardParams, PlayerFilter, PlayerSort, PlayersParams, Position, ProScheduleParams,
    ProTeamsParams, ProjectionsParams, RosterParams, ScoreboardParams, Scoring, SeasonParams,
    StandingsParams, TeamsParams, TransactionType, TransactionsParams,
};
use strum::IntoEnumIterator;
use time::{Date, OffsetDateTime};

const WEEK: time::Duration = time::Duration::days(7);
const PAUSE: Duration = Duration::from_millis(750);

#[tokio::main]
async fn main() -> ExitCode {
    let mut report = Report::default();
    let setup = run(&mut report).await;
    println!("{} ok, {} failed", report.passed, report.failed.len());
    if !report.failed.is_empty() {
        eprintln!("failed: {}", report.failed.join(", "));
        return ExitCode::from(1);
    }
    match setup {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

#[derive(Default)]
struct Report {
    passed: u32,
    failed: Vec<&'static str>,
}

async fn run(report: &mut Report) -> Result<(), String> {
    let public = Client::public().map_err(|e| e.to_string())?;
    check(report, "pro_teams", || async {
        public.pro_teams_body(ProTeamsParams::new(2025)).await
    })
    .await;
    check(report, "pro_schedule", || async {
        public.pro_schedule_body(ProScheduleParams::new(2025)).await
    })
    .await;
    let window = NflScoreboardParams::new(20251130, 20251201).map_err(|e| e.to_string())?;
    check(report, "nfl_scoreboard", || async {
        public.nfl_scoreboard_body(window).await
    })
    .await;
    let today = OffsetDateTime::now_utc().date();
    let upcoming = NflScoreboardParams::new(yyyymmdd(today), yyyymmdd(today + WEEK))
        .map_err(|e| e.to_string())?;
    check(report, "nfl_scoreboard, next 7 days", || async {
        public.nfl_scoreboard_body(upcoming).await
    })
    .await;
    let month = NflScoreboardParams::new(20250901, 20250930).map_err(|e| e.to_string())?;
    check(report, "models.nfl_scoreboard, one month", || async {
        public.nfl_scoreboard(month).await
    })
    .await;
    let season: u16 = std::env::var("ESPN_SEASON")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    check(report, "models.current_week", || async {
        public.current_week().await
    })
    .await;
    check(report, "game_state", || async {
        public.game_state_body(GameStateParams::new(season)).await
    })
    .await;
    check(report, "players_wl", || async {
        public.players_wl_body(SeasonParams::new(season)).await
    })
    .await;
    let week = PlayersParams::new(2025, 13).filter(PlayerFilter::new().limit(25));
    check(report, "players, no league", || async {
        public.players_body(week.clone(), 0).await
    })
    .await;
    let standard = public.clone().with_scoring(Scoring::Standard);
    check(report, "models.projections, no league", || async {
        standard.projections(week).await
    })
    .await;
    check(report, "models.player_card, no league", || async {
        public
            .player_card(PlayerCardParams::new(2025, 3139477, 13))
            .await
    })
    .await;

    let names = ["ESPN_LEAGUE_ID", "ESPN_S2", "ESPN_SWID"];
    let [league_id, espn_s2, swid] =
        names.map(|name| std::env::var(name).ok().filter(|v| !v.is_empty()));
    let (league_id, espn_s2, swid) = match (league_id, espn_s2, swid) {
        (Some(league_id), Some(espn_s2), Some(swid)) => (league_id, espn_s2, swid),
        (None, None, None) => {
            println!("league reads skipped: {} are not set", names.join(", "));
            return Ok(());
        }
        _ => return Err(format!("set all of {}, or none", names.join(", "))),
    };
    let league_id: u32 = league_id
        .trim()
        .parse()
        .map_err(|_| "ESPN_LEAGUE_ID is not a number".to_owned())?;
    let client = Client::new(league_id)
        .and_then(|c| c.with_cookies(&espn_s2, &swid))
        .map_err(|e| e.to_string())?;
    drop((espn_s2, swid));

    check(report, "league", || async {
        client.league_body(LeagueParams::new(season)).await
    })
    .await;
    check(report, "teams", || async {
        client.teams_body(TeamsParams::new(season)).await
    })
    .await;
    let week = 1;
    check(report, "roster", || async {
        client.roster_body(RosterParams::new(season, week)).await
    })
    .await;
    check(report, "scoreboard", || async {
        client
            .scoreboard_body(ScoreboardParams::new(season, week))
            .await
    })
    .await;
    check(report, "boxscores", || async {
        client
            .boxscore_body(BoxscoreParams::new(season, week))
            .await
    })
    .await;
    check(report, "draft", || async {
        client.draft_body(DraftParams::new(season)).await
    })
    .await;
    check(report, "players", || async {
        client
            .players_body(PlayersParams::new(season, week), 0)
            .await
    })
    .await;
    check(report, "free_agents", || async {
        client
            .free_agents_body(FreeAgentsParams::new(season, week), 0)
            .await
    })
    .await;
    check(report, "projections", || async {
        client
            .projections_body(ProjectionsParams::new(season, week), 0)
            .await
    })
    .await;
    check(report, "player_card", || async {
        client
            .player_card_body(PlayerCardParams::new(season, 3139477, week))
            .await
    })
    .await;
    check(report, "transactions", || async {
        client
            .transactions_body(TransactionsParams::new(season, week, week), week)
            .await
    })
    .await;
    check(report, "transactions, every type", || async {
        let types: Vec<TransactionType> = TransactionType::iter().collect();
        let params = TransactionsParams::new(season, week, week).types(types);
        client.transactions_body(params, week).await
    })
    .await;
    check(report, "recent_activity", || async {
        client.activity_body(ActivityParams::new(season)).await
    })
    .await;
    check(report, "message_board", || async {
        client
            .message_board_body(MessageBoardParams::new(season))
            .await
    })
    .await;
    check(report, "communication_index", || async {
        client
            .communication_index_body(SeasonParams::new(season))
            .await
    })
    .await;
    check(report, "matchup", || async {
        client.matchup_body(MatchupParams::new(season, week)).await
    })
    .await;
    check(report, "current_scoreboard", || async {
        client
            .current_scoreboard_body(SeasonParams::new(season))
            .await
    })
    .await;
    check(report, "standings", || async {
        client.standings_body(StandingsParams::new(season)).await
    })
    .await;
    check(report, "live_scoring", || async {
        client.live_scoring_body(SeasonParams::new(season)).await
    })
    .await;
    check(report, "pending_transactions", || async {
        client
            .pending_transactions_body(SeasonParams::new(season))
            .await
    })
    .await;
    check(report, "positional_ratings", || async {
        client
            .positional_ratings_body(SeasonParams::new(season))
            .await
    })
    .await;
    check(report, "top_performers", || async {
        client.top_performers_body(SeasonParams::new(season)).await
    })
    .await;
    check(report, "history_standings", || async {
        client.history_standings_body().await
    })
    .await;
    check(report, "models.league", || async {
        client.league(LeagueParams::new(season)).await
    })
    .await;
    check(report, "models.teams", || async {
        client.teams(TeamsParams::new(season)).await
    })
    .await;
    check(report, "models.standings", || async {
        client.standings(StandingsParams::new(season)).await
    })
    .await;
    check(report, "models.roster_for_week", || async {
        client
            .roster_for_week(RosterParams::new(season, week))
            .await
    })
    .await;
    check(report, "models.scoreboard", || async {
        client.scoreboard(ScoreboardParams::new(season, week)).await
    })
    .await;
    check(report, "models.boxscores", || async {
        client.boxscores(BoxscoreParams::new(season, week)).await
    })
    .await;
    check(report, "models.draft", || async {
        client.draft(DraftParams::new(season)).await
    })
    .await;
    check(report, "models.players", || async {
        client.players(PlayersParams::new(season, week)).await
    })
    .await;
    check(report, "models.players filtered", || async {
        let filter = PlayerFilter::new()
            .positions([LineupSlot::RunningBack])
            .sort(PlayerSort::WeekProjection)
            .limit(5);
        let params = PlayersParams::new(season, week).filter(filter);
        let players = client.players(params).await?;
        let wanted = |p: &Player| p.position == Some(Position::Rb);
        if players.len() == 5 && players.iter().all(wanted) {
            Ok(())
        } else {
            Err(Error::InvalidPlayerFilter)
        }
    })
    .await;
    check(report, "models.free_agents", || async {
        client
            .free_agents(FreeAgentsParams::new(season, week))
            .await
    })
    .await;
    check(report, "models.projections", || async {
        client
            .projections(ProjectionsParams::new(season, week))
            .await
    })
    .await;
    check(report, "models.player_card", || async {
        client
            .player_card(PlayerCardParams::new(season, 3139477, week))
            .await
    })
    .await;
    check(report, "models.transactions", || async {
        client
            .transactions(TransactionsParams::new(season, week, week))
            .await
    })
    .await;
    check(report, "models.recent_activity", || async {
        client.recent_activity(ActivityParams::new(season)).await
    })
    .await;
    check(report, "models.message_board", || async {
        client.message_board(MessageBoardParams::new(season)).await
    })
    .await;
    check(report, "models.pro_teams", || async {
        client.pro_teams(ProTeamsParams::new(season)).await
    })
    .await;
    check(report, "models.pro_schedule", || async {
        client.pro_schedule(ProScheduleParams::new(season)).await
    })
    .await;
    check(report, "models.nfl_scoreboard", || async {
        client.nfl_scoreboard(window).await
    })
    .await;
    Ok(())
}

fn yyyymmdd(date: Date) -> u32 {
    date.year().unsigned_abs() * 10_000
        + u32::from(u8::from(date.month())) * 100
        + u32::from(date.day())
}

async fn check<T, F, Fut>(report: &mut Report, name: &'static str, call: F)
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<T, Error>>,
{
    tokio::time::sleep(PAUSE).await;
    match call().await {
        Ok(_) => {
            println!("{name}\tok");
            report.passed += 1;
        }
        Err(err) => {
            eprintln!("{name}\t{err}");
            report.failed.push(name);
        }
    }
}
