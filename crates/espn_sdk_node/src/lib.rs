mod errors;
mod models;

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};

use espn_sdk_core::{
    ActivityParams, BoxscoreParams, Client as Core, DraftParams, GameStateParams, LeagueParams,
    MatchupParams, MessageBoardParams, NflScoreboardParams, PlayerCardParams, PlayersParams,
    ProScheduleParams, ProTeamsParams, RosterParams, ScoreboardParams, SeasonParams,
    StandingsParams, TeamsParams, TransactionsParams,
};
use napi::bindgen_prelude::*;
use napi_derive::napi;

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

    #[napi(ts_return_type = "{ [id: string]: string }")]
    pub fn stat_names() -> HashMap<String, String> {
        espn_sdk_core::stat_names()
            .into_iter()
            .map(|(id, name)| (id.to_string(), name.into_owned()))
            .collect()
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
        self.read(|client| async move { client.league_body(LeagueParams::new(season)).await })
            .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn teams_body(&self, season: u16) -> Read<String> {
        self.read(|client| async move { client.teams_body(TeamsParams::new(season)).await })
            .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn roster_body(&self, season: u16, scoring_period: u16) -> Read<String> {
        self.read(|client| async move {
            client
                .roster_body(RosterParams::new(season, scoring_period))
                .await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn scoreboard_body(&self, season: u16, scoring_period: u16) -> Read<String> {
        self.read(|client| async move {
            client
                .scoreboard_body(ScoreboardParams::new(season, scoring_period))
                .await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn boxscore_body(&self, season: u16, scoring_period: u16) -> Read<String> {
        self.read(|client| async move {
            client
                .boxscore_body(BoxscoreParams::new(season, scoring_period))
                .await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn draft_body(&self, season: u16) -> Read<String> {
        self.read(|client| async move { client.draft_body(DraftParams::new(season)).await })
            .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn players_body(
        &self,
        season: u16,
        scoring_period: u16,
        offset: u32,
        filter: Option<PlayerFilter>,
    ) -> Read<String> {
        self.read(|client| async move {
            let params = players_params(season, scoring_period, filter)?;
            client.players_body(params, offset).await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn free_agents_body(
        &self,
        season: u16,
        scoring_period: u16,
        offset: u32,
        filter: Option<PlayerFilter>,
    ) -> Read<String> {
        self.read(|client| async move {
            let params = players_params(season, scoring_period, filter)?;
            client.free_agents_body(params, offset).await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn projections_body(
        &self,
        season: u16,
        scoring_period: u16,
        offset: u32,
        filter: Option<PlayerFilter>,
    ) -> Read<String> {
        self.read(|client| async move {
            let params = players_params(season, scoring_period, filter)?;
            client.projections_body(params, offset).await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn player_card_body(
        &self,
        season: u16,
        player_id: i64,
        scoring_period: u16,
    ) -> Read<String> {
        self.read(|client| async move {
            client
                .player_card_body(PlayerCardParams::new(season, player_id, scoring_period))
                .await
        })
        .await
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
        self.read(|client| async move {
            let params = transactions_params(season, start, end, types)?;
            client.transactions_body(params, scoring_period).await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn activity_body(&self, season: u16, limit: Option<u32>) -> Read<String> {
        self.read(
            |client| async move { client.activity_body(activity_params(season, limit)).await },
        )
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn message_board_body(&self, season: u16) -> Read<String> {
        self.read(|client| async move {
            client
                .message_board_body(MessageBoardParams::new(season))
                .await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn pro_teams_body(&self, season: u16) -> Read<String> {
        self.read(|client| async move { client.pro_teams_body(ProTeamsParams::new(season)).await })
            .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn pro_schedule_body(&self, season: u16) -> Read<String> {
        self.read(|client| async move {
            client
                .pro_schedule_body(ProScheduleParams::new(season))
                .await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn nfl_scoreboard_body(&self, start: u32, end: u32) -> Read<String> {
        self.read(|client| async move {
            let params = NflScoreboardParams::new(start, end)?;
            client.nfl_scoreboard_body(params).await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn matchup_body(&self, season: u16, matchup_period: u16) -> Read<String> {
        self.read(|client| async move {
            client
                .matchup_body(MatchupParams::new(season, matchup_period))
                .await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn history_standings_body(&self) -> Read<String> {
        self.read(|client| async move { client.history_standings_body().await })
            .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn current_scoreboard_body(&self, season: u16) -> Read<String> {
        self.read(|client| async move {
            client
                .current_scoreboard_body(SeasonParams::new(season))
                .await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn standings_body(&self, season: u16) -> Read<String> {
        self.read(|client| async move { client.standings_body(StandingsParams::new(season)).await })
            .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn live_scoring_body(&self, season: u16) -> Read<String> {
        self.read(|client| async move { client.live_scoring_body(SeasonParams::new(season)).await })
            .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn pending_transactions_body(&self, season: u16) -> Read<String> {
        self.read(|client| async move {
            client
                .pending_transactions_body(SeasonParams::new(season))
                .await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn positional_ratings_body(&self, season: u16) -> Read<String> {
        self.read(|client| async move {
            client
                .positional_ratings_body(SeasonParams::new(season))
                .await
        })
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn top_performers_body(&self, season: u16) -> Read<String> {
        self.read(
            |client| async move { client.top_performers_body(SeasonParams::new(season)).await },
        )
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn game_body(&self) -> Read<String> {
        self.read(|client| async move { client.game_body().await })
            .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn game_state_body(&self, season: u16) -> Read<String> {
        self.read(
            |client| async move { client.game_state_body(GameStateParams::new(season)).await },
        )
        .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn players_wl_body(&self, season: u16) -> Read<String> {
        self.read(|client| async move { client.players_wl_body(SeasonParams::new(season)).await })
            .await
    }

    #[napi(ts_return_type = "Promise<string>")]
    pub async fn communication_index_body(&self, season: u16) -> Read<String> {
        self.read(|client| async move {
            client
                .communication_index_body(SeasonParams::new(season))
                .await
        })
        .await
    }
}

impl Client {
    /// The JSON text ESPN sent, unchanged, once the read has checked it.
    async fn read<T, F, Fut>(&self, read: F) -> Read<String>
    where
        F: FnOnce(Core) -> Fut,
        Fut: Future<Output = std::result::Result<T, espn_sdk_core::Error>>,
    {
        Read(self.inner.core().text(read).await)
    }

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
