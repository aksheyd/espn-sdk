mod errors;
mod models;
mod params;

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::{Arc, Mutex};

use espn_sdk_core::{
    BoxscoreParams, Client as Core, DraftParams, Error, GameStateParams, LeagueParams,
    MatchupParams, MessageBoardParams, NflScoreboardParams, PlayerCardParams, PlayersParams,
    ProScheduleParams, ProTeamsParams, RosterParams, ScoreboardParams, SeasonParams,
    StandingsParams, TeamsParams,
};
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;

use crate::errors::py_err;
use crate::models::Models;
use crate::params::{activity_params, player_filter, transactions_params};

type Shared = Arc<Mutex<Core>>;

#[pyclass]
struct Client {
    inner: Shared,
}

#[pymethods]
impl Client {
    #[staticmethod]
    fn new(league_id: u32) -> PyResult<Self> {
        let core = Core::new(league_id).map_err(py_err)?;
        Ok(Self {
            inner: Arc::new(Mutex::new(core)),
        })
    }

    #[staticmethod]
    fn public() -> PyResult<Self> {
        let core = Core::public().map_err(py_err)?;
        Ok(Self {
            inner: Arc::new(Mutex::new(core)),
        })
    }

    #[staticmethod]
    fn stat_names() -> BTreeMap<String, String> {
        espn_sdk_core::stat_names()
            .into_iter()
            .map(|(id, name)| (id.to_string(), name.into_owned()))
            .collect()
    }

    fn with_cookies(&self, espn_s2: &str, swid: &str) -> PyResult<()> {
        self.update(|core| core.with_cookies(espn_s2, swid))
    }

    fn with_proxy(&self, url: &str) -> PyResult<()> {
        self.update(|core| core.with_proxy(url))
    }

    fn with_max_retries(&self, max_retries: u32) -> PyResult<()> {
        self.update(|core| Ok(core.with_max_retries(max_retries)))
    }

    fn with_scoring(&self, scoring: &str) -> PyResult<()> {
        self.update(|core| core.with_scoring_name(scoring))
    }

    fn models(&self) -> Models {
        Models::new(self.inner.clone())
    }

    fn league_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client.league_body(LeagueParams::new(season)).await
        })
    }

    fn teams_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client.teams_body(TeamsParams::new(season)).await
        })
    }

    fn roster_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client
                .roster_body(RosterParams::new(season, scoring_period))
                .await
        })
    }

    fn scoreboard_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client
                .scoreboard_body(ScoreboardParams::new(season, scoring_period))
                .await
        })
    }

    fn boxscore_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client
                .boxscore_body(BoxscoreParams::new(season, scoring_period))
                .await
        })
    }

    fn draft_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client.draft_body(DraftParams::new(season)).await
        })
    }

    #[allow(clippy::too_many_arguments)]
    #[pyo3(signature = (season, scoring_period, offset, positions=None, nfl_teams=None, ids=None, name=None, sort=None, limit=None))]
    fn players_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
        offset: u32,
        positions: Option<Vec<String>>,
        nfl_teams: Option<Vec<String>>,
        ids: Option<Vec<i64>>,
        name: Option<String>,
        sort: Option<String>,
        limit: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            let filter = player_filter(positions, nfl_teams, ids, name, sort, limit)?;
            let params = PlayersParams::new(season, scoring_period).filter(filter);
            client.players_body(params, offset).await
        })
    }

    #[allow(clippy::too_many_arguments)]
    #[pyo3(signature = (season, scoring_period, offset, positions=None, nfl_teams=None, ids=None, name=None, sort=None, limit=None))]
    fn free_agents_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
        offset: u32,
        positions: Option<Vec<String>>,
        nfl_teams: Option<Vec<String>>,
        ids: Option<Vec<i64>>,
        name: Option<String>,
        sort: Option<String>,
        limit: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            let filter = player_filter(positions, nfl_teams, ids, name, sort, limit)?;
            let params = PlayersParams::new(season, scoring_period).filter(filter);
            client.free_agents_body(params, offset).await
        })
    }

    #[allow(clippy::too_many_arguments)]
    #[pyo3(signature = (season, scoring_period, offset, positions=None, nfl_teams=None, ids=None, name=None, sort=None, limit=None))]
    fn projections_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
        offset: u32,
        positions: Option<Vec<String>>,
        nfl_teams: Option<Vec<String>>,
        ids: Option<Vec<i64>>,
        name: Option<String>,
        sort: Option<String>,
        limit: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            let filter = player_filter(positions, nfl_teams, ids, name, sort, limit)?;
            let params = PlayersParams::new(season, scoring_period).filter(filter);
            client.projections_body(params, offset).await
        })
    }

    fn player_card_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        player_id: i64,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client
                .player_card_body(PlayerCardParams::new(season, player_id, scoring_period))
                .await
        })
    }

    #[pyo3(signature = (season, start, end, scoring_period, types=None))]
    fn transactions_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        start: u16,
        end: u16,
        scoring_period: u16,
        types: Option<Vec<String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            let params = transactions_params(season, start, end, types)?;
            client.transactions_body(params, scoring_period).await
        })
    }

    #[pyo3(signature = (season, limit=None))]
    fn activity_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        limit: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client.activity_body(activity_params(season, limit)).await
        })
    }

    fn message_board_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client
                .message_board_body(MessageBoardParams::new(season))
                .await
        })
    }

    fn pro_teams_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client.pro_teams_body(ProTeamsParams::new(season)).await
        })
    }

    fn pro_schedule_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client
                .pro_schedule_body(ProScheduleParams::new(season))
                .await
        })
    }

    fn nfl_scoreboard_body<'py>(
        &self,
        py: Python<'py>,
        start: u32,
        end: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            let params = NflScoreboardParams::new(start, end)?;
            client.nfl_scoreboard_body(params).await
        })
    }

    fn matchup_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        matchup_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client
                .matchup_body(MatchupParams::new(season, matchup_period))
                .await
        })
    }

    fn history_standings_body<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client.history_standings_body().await
        })
    }

    fn current_scoreboard_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client
                .current_scoreboard_body(SeasonParams::new(season))
                .await
        })
    }

    fn standings_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client.standings_body(StandingsParams::new(season)).await
        })
    }

    fn live_scoring_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client.live_scoring_body(SeasonParams::new(season)).await
        })
    }

    fn pending_transactions_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client
                .pending_transactions_body(SeasonParams::new(season))
                .await
        })
    }

    fn positional_ratings_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client
                .positional_ratings_body(SeasonParams::new(season))
                .await
        })
    }

    fn top_performers_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client.top_performers_body(SeasonParams::new(season)).await
        })
    }

    fn game_body<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move { client.game_body().await })
    }

    fn game_state_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client.game_state_body(GameStateParams::new(season)).await
        })
    }

    fn players_wl_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client.players_wl_body(SeasonParams::new(season)).await
        })
    }

    fn communication_index_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |client| async move {
            client
                .communication_index_body(SeasonParams::new(season))
                .await
        })
    }
}

impl Client {
    /// The JSON text ESPN sent, unchanged, once the read has checked it.
    fn read<'py, T, F, Fut>(&self, py: Python<'py>, read: F) -> PyResult<Bound<'py, PyAny>>
    where
        F: FnOnce(Core) -> Fut + Send + 'static,
        Fut: Future<Output = Result<T, Error>> + Send,
        T: Send,
    {
        let core = self
            .inner
            .lock()
            .map_err(|_| PyRuntimeError::new_err("client lock"))?
            .clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            core.text(read).await.map_err(py_err)
        })
    }

    fn update(&self, change: impl FnOnce(Core) -> Result<Core, Error>) -> PyResult<()> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| PyRuntimeError::new_err("client lock"))?;
        *guard = change(guard.clone()).map_err(py_err)?;
        Ok(())
    }
}

#[pymodule]
fn espn_sdk(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Client>()?;
    m.add_class::<Models>()?;
    errors::register(m)
}
