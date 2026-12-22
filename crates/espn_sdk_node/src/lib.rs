mod errors;

use std::sync::{Mutex, PoisonError};

use espn_sdk_core::{
    ActivityParams, BoxscoreParams, Client as Core, DraftParams, FreeAgentsParams, GameStateParams,
    LeagueParams, MatchupParams, MessageBoardParams, NflScoreboardParams, PlayerCardParams,
    PlayersParams, ProScheduleParams, ProTeamsParams, ProjectionsParams, RosterParams,
    ScoreboardParams, SeasonParams, StandingsParams, TeamsParams, TransactionsParams,
};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use serde::Serialize;

use crate::errors::{input_err, Code, Read};

#[napi]
pub struct Client {
    inner: Mutex<Core>,
}

#[napi]
impl Client {
    #[napi(factory)]
    pub fn new(league_id: u32) -> Result<Self, Code> {
        Core::new(league_id).map(Self::from_core).map_err(input_err)
    }

    #[napi(factory)]
    pub fn public_client() -> Result<Self, Code> {
        Core::public().map(Self::from_core).map_err(input_err)
    }

    #[napi]
    pub fn with_cookies(&self, espn_s2: String, swid: String) -> Result<(), Code> {
        self.update(|core| core.with_cookies(&espn_s2, &swid))
    }

    #[napi]
    pub fn with_proxy(&self, url: String) -> Result<(), Code> {
        self.update(|core| core.with_proxy(&url))
    }

    #[napi]
    pub fn with_max_retries(&self, max_retries: u32) -> Result<(), Code> {
        self.update(|core| Ok(core.with_max_retries(max_retries)))
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn league_body(&self, season: u16) -> Read<String> {
        json_of(self.core().league_body(LeagueParams::new(season)).await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn teams_body(&self, season: u16) -> Read<String> {
        json_of(self.core().teams_body(TeamsParams::new(season)).await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn roster_body(&self, season: u16, scoring_period: u16) -> Read<String> {
        json_of(
            self.core()
                .roster_body(RosterParams::new(season, scoring_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn scoreboard_body(&self, season: u16, scoring_period: u16) -> Read<String> {
        json_of(
            self.core()
                .scoreboard_body(ScoreboardParams::new(season, scoring_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn boxscore_body(&self, season: u16, scoring_period: u16) -> Read<String> {
        json_of(
            self.core()
                .boxscore_body(BoxscoreParams::new(season, scoring_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn draft_body(&self, season: u16) -> Read<String> {
        json_of(self.core().draft_body(DraftParams::new(season)).await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn players_body(
        &self,
        season: u16,
        scoring_period: u16,
        offset: u32,
    ) -> Read<String> {
        json_of(
            self.core()
                .players_body(PlayersParams::new(season, scoring_period), offset)
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn free_agents_body(
        &self,
        season: u16,
        scoring_period: u16,
        offset: u32,
    ) -> Read<String> {
        json_of(
            self.core()
                .free_agents_body(FreeAgentsParams::new(season, scoring_period), offset)
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn projections_body(
        &self,
        season: u16,
        scoring_period: u16,
        offset: u32,
    ) -> Read<String> {
        json_of(
            self.core()
                .projections_body(ProjectionsParams::new(season, scoring_period), offset)
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn player_card_body(
        &self,
        season: u16,
        player_id: i64,
        scoring_period: u16,
    ) -> Read<String> {
        json_of(
            self.core()
                .player_card_body(PlayerCardParams::new(season, player_id, scoring_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn transactions_body(
        &self,
        season: u16,
        start: u16,
        end: u16,
        scoring_period: u16,
    ) -> Read<String> {
        json_of(
            self.core()
                .transactions_body(TransactionsParams::new(season, start, end), scoring_period)
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn activity_body(&self, season: u16) -> Read<String> {
        json_of(self.core().activity_body(ActivityParams::new(season)).await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn message_board_body(&self, season: u16) -> Read<String> {
        json_of(
            self.core()
                .message_board_body(MessageBoardParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn pro_teams_body(&self, season: u16) -> Read<String> {
        json_of(
            self.core()
                .pro_teams_body(ProTeamsParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn pro_schedule_body(&self, season: u16) -> Read<String> {
        json_of(
            self.core()
                .pro_schedule_body(ProScheduleParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn nfl_scoreboard_body(&self, start: u32, end: u32) -> Read<String> {
        let read = async {
            let params = NflScoreboardParams::new(start, end)?;
            self.core().nfl_scoreboard_body(params).await
        };
        json_of(read.await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn matchup_body(&self, season: u16, matchup_period: u16) -> Read<String> {
        json_of(
            self.core()
                .matchup_body(MatchupParams::new(season, matchup_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn history_standings_body(&self) -> Read<String> {
        json_of(self.core().history_standings_body().await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn current_scoreboard_body(&self, season: u16) -> Read<String> {
        json_of(
            self.core()
                .current_scoreboard_body(SeasonParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn standings_body(&self, season: u16) -> Read<String> {
        json_of(
            self.core()
                .standings_body(StandingsParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn live_scoring_body(&self, season: u16) -> Read<String> {
        json_of(
            self.core()
                .live_scoring_body(SeasonParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn pending_transactions_body(&self, season: u16) -> Read<String> {
        json_of(
            self.core()
                .pending_transactions_body(SeasonParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn positional_ratings_body(&self, season: u16) -> Read<String> {
        json_of(
            self.core()
                .positional_ratings_body(SeasonParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn top_performers_body(&self, season: u16) -> Read<String> {
        json_of(
            self.core()
                .top_performers_body(SeasonParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn game_state_body(&self, season: u16) -> Read<String> {
        json_of(
            self.core()
                .game_state_body(GameStateParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn players_wl_body(&self, season: u16) -> Read<String> {
        json_of(self.core().players_wl_body(SeasonParams::new(season)).await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn communication_index_body(&self, season: u16) -> Read<String> {
        json_of(
            self.core()
                .communication_index_body(SeasonParams::new(season))
                .await,
        )
    }
}

impl Client {
    fn from_core(core: Core) -> Self {
        Self {
            inner: Mutex::new(core),
        }
    }

    fn core(&self) -> Core {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn update(
        &self,
        change: impl FnOnce(Core) -> std::result::Result<Core, espn_sdk_core::Error>,
    ) -> Result<(), Code> {
        let mut core = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        *core = change(core.clone()).map_err(input_err)?;
        Ok(())
    }
}

fn json_of<T: Serialize>(read: std::result::Result<T, espn_sdk_core::Error>) -> Read<String> {
    Read(
        read.and_then(|body| {
            serde_json::to_string(&body).map_err(|_| espn_sdk_core::Error::Request)
        }),
    )
}
