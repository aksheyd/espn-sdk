mod errors;
mod models;

use std::sync::{Arc, Mutex, PoisonError};

use espn_sdk_core::{
    ActivityParams, BoxscoreParams, Client as Core, DraftParams, GameStateParams, LeagueParams,
    MatchupParams, MessageBoardParams, NflScoreboardParams, PlayerCardParams, PlayersParams,
    ProScheduleParams, ProTeamsParams, RosterParams, ScoreboardParams, SeasonParams,
    StandingsParams, TeamsParams, TransactionsParams,
};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use serde::Serialize;

use crate::errors::{input_err, Code, Read};
use crate::models::Models;

#[napi(object)]
pub struct PlayerFilter {
    pub positions: Option<Vec<String>>,
    pub nfl_teams: Option<Vec<String>>,
    pub ids: Option<Vec<i64>>,
    pub name: Option<String>,
    #[napi(ts_type = "PlayerSort")]
    pub sort: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Clone)]
pub(crate) struct Shared(Arc<Mutex<Core>>);

impl Shared {
    pub(crate) fn core(&self) -> Core {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

#[napi]
pub struct Client {
    inner: Shared,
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

    #[napi]
    pub fn with_scoring(
        &self,
        #[napi(ts_arg_type = "'standard' | 'ppr'")] scoring: String,
    ) -> Result<(), Code> {
        self.update(|core| core.with_scoring_name(&scoring))
    }

    #[napi]
    pub fn models(&self) -> Models {
        Models::new(self.inner.clone())
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn league_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .league_body(LeagueParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn teams_body(&self, season: u16) -> Read<String> {
        json_of(self.inner.core().teams_body(TeamsParams::new(season)).await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn roster_body(&self, season: u16, scoring_period: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .roster_body(RosterParams::new(season, scoring_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn scoreboard_body(&self, season: u16, scoring_period: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .scoreboard_body(ScoreboardParams::new(season, scoring_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn boxscore_body(&self, season: u16, scoring_period: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .boxscore_body(BoxscoreParams::new(season, scoring_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn draft_body(&self, season: u16) -> Read<String> {
        json_of(self.inner.core().draft_body(DraftParams::new(season)).await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn players_body(
        &self,
        season: u16,
        scoring_period: u16,
        offset: u32,
        filter: Option<PlayerFilter>,
    ) -> Read<String> {
        let read = async {
            let params = players_params(season, scoring_period, filter)?;
            self.inner.core().players_body(params, offset).await
        };
        json_of(read.await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn free_agents_body(
        &self,
        season: u16,
        scoring_period: u16,
        offset: u32,
        filter: Option<PlayerFilter>,
    ) -> Read<String> {
        let read = async {
            let params = players_params(season, scoring_period, filter)?;
            self.inner.core().free_agents_body(params, offset).await
        };
        json_of(read.await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn projections_body(
        &self,
        season: u16,
        scoring_period: u16,
        offset: u32,
        filter: Option<PlayerFilter>,
    ) -> Read<String> {
        let read = async {
            let params = players_params(season, scoring_period, filter)?;
            self.inner.core().projections_body(params, offset).await
        };
        json_of(read.await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn player_card_body(
        &self,
        season: u16,
        player_id: i64,
        scoring_period: u16,
    ) -> Read<String> {
        json_of(
            self.inner
                .core()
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
        types: Option<Vec<String>>,
    ) -> Read<String> {
        let read = async {
            let params = transactions_params(season, start, end, types)?;
            self.inner
                .core()
                .transactions_body(params, scoring_period)
                .await
        };
        json_of(read.await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn activity_body(&self, season: u16, limit: Option<u32>) -> Read<String> {
        json_of(
            self.inner
                .core()
                .activity_body(activity_params(season, limit))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn message_board_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .message_board_body(MessageBoardParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn pro_teams_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .pro_teams_body(ProTeamsParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn pro_schedule_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .pro_schedule_body(ProScheduleParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn nfl_scoreboard_body(&self, start: u32, end: u32) -> Read<String> {
        let read = async {
            let params = NflScoreboardParams::new(start, end)?;
            self.inner.core().nfl_scoreboard_body(params).await
        };
        json_of(read.await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn matchup_body(&self, season: u16, matchup_period: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .matchup_body(MatchupParams::new(season, matchup_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn history_standings_body(&self) -> Read<String> {
        json_of(self.inner.core().history_standings_body().await)
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn current_scoreboard_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .current_scoreboard_body(SeasonParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn standings_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .standings_body(StandingsParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn live_scoring_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .live_scoring_body(SeasonParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn pending_transactions_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .pending_transactions_body(SeasonParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn positional_ratings_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .positional_ratings_body(SeasonParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn top_performers_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .top_performers_body(SeasonParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn game_state_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .game_state_body(GameStateParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn players_wl_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .players_wl_body(SeasonParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn communication_index_body(&self, season: u16) -> Read<String> {
        json_of(
            self.inner
                .core()
                .communication_index_body(SeasonParams::new(season))
                .await,
        )
    }
}

impl Client {
    fn from_core(core: Core) -> Self {
        Self {
            inner: Shared(Arc::new(Mutex::new(core))),
        }
    }

    fn update(
        &self,
        change: impl FnOnce(Core) -> std::result::Result<Core, espn_sdk_core::Error>,
    ) -> Result<(), Code> {
        let mut core = self.inner.0.lock().unwrap_or_else(PoisonError::into_inner);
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

pub(crate) fn players_params(
    season: u16,
    scoring_period: u16,
    filter: Option<PlayerFilter>,
) -> std::result::Result<PlayersParams, espn_sdk_core::Error> {
    let params = PlayersParams::new(season, scoring_period);
    let Some(wanted) = filter else {
        return Ok(params);
    };
    let mut filter = espn_sdk_core::PlayerFilter::new()
        .position_names(&wanted.positions.unwrap_or_default())?
        .nfl_team_names(&wanted.nfl_teams.unwrap_or_default())?
        .ids(wanted.ids.unwrap_or_default());
    if let Some(name) = wanted.name {
        filter = filter.name(name);
    }
    if let Some(sort) = wanted.sort {
        filter = filter.sort_name(&sort)?;
    }
    if let Some(limit) = wanted.limit {
        filter = filter.limit(limit);
    }
    Ok(params.filter(filter))
}

pub(crate) fn activity_params(season: u16, limit: Option<u32>) -> ActivityParams {
    let params = ActivityParams::new(season);
    match limit {
        Some(limit) => params.limit(limit),
        None => params,
    }
}

pub(crate) fn transactions_params(
    season: u16,
    start: u16,
    end: u16,
    types: Option<Vec<String>>,
) -> std::result::Result<TransactionsParams, espn_sdk_core::Error> {
    let params = TransactionsParams::new(season, start, end);
    match types {
        Some(types) => params.type_names(&types),
        None => Ok(params),
    }
}
