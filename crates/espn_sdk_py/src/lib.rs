mod errors;
mod models;
mod params;

use std::sync::{Arc, Mutex};

use espn_sdk_core::{
    BoxscoreParams, Client as Core, DraftParams, GameStateParams, LeagueParams, MatchupParams,
    MessageBoardParams, NflScoreboardParams, PlayerCardParams, PlayersParams, ProScheduleParams,
    ProTeamsParams, RosterParams, ScoreboardParams, SeasonParams, StandingsParams, TeamsParams,
};
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use serde::Serialize;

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
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .league_body(LeagueParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn teams_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .teams_body(TeamsParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn roster_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .roster_body(RosterParams::new(season, scoring_period))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn scoreboard_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .scoreboard_body(ScoreboardParams::new(season, scoring_period))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn boxscore_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .boxscore_body(BoxscoreParams::new(season, scoring_period))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn draft_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .draft_body(DraftParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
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
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let filter =
                player_filter(positions, nfl_teams, ids, name, sort, limit).map_err(py_err)?;
            let params = PlayersParams::new(season, scoring_period).filter(filter);
            let body = client.players_body(params, offset).await.map_err(py_err)?;
            json_of(&body)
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
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let filter =
                player_filter(positions, nfl_teams, ids, name, sort, limit).map_err(py_err)?;
            let params = PlayersParams::new(season, scoring_period).filter(filter);
            let body = client
                .free_agents_body(params, offset)
                .await
                .map_err(py_err)?;
            json_of(&body)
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
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let filter =
                player_filter(positions, nfl_teams, ids, name, sort, limit).map_err(py_err)?;
            let params = PlayersParams::new(season, scoring_period).filter(filter);
            let body = client
                .projections_body(params, offset)
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn player_card_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        player_id: i64,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .player_card_body(PlayerCardParams::new(season, player_id, scoring_period))
                .await
                .map_err(py_err)?;
            json_of(&body)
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
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let params = transactions_params(season, start, end, types).map_err(py_err)?;
            let body = client
                .transactions_body(params, scoring_period)
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    #[pyo3(signature = (season, limit=None))]
    fn activity_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        limit: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .activity_body(activity_params(season, limit))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn message_board_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .message_board_body(MessageBoardParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn pro_teams_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .pro_teams_body(ProTeamsParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn pro_schedule_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .pro_schedule_body(ProScheduleParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn nfl_scoreboard_body<'py>(
        &self,
        py: Python<'py>,
        start: u32,
        end: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let params = NflScoreboardParams::new(start, end).map_err(py_err)?;
            let body = client.nfl_scoreboard_body(params).await.map_err(py_err)?;
            json_of(&body)
        })
    }

    fn matchup_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        matchup_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .matchup_body(MatchupParams::new(season, matchup_period))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn history_standings_body<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client.history_standings_body().await.map_err(py_err)?;
            json_of(&body)
        })
    }

    fn current_scoreboard_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .current_scoreboard_body(SeasonParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn standings_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .standings_body(StandingsParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn live_scoring_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .live_scoring_body(SeasonParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn pending_transactions_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .pending_transactions_body(SeasonParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn positional_ratings_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .positional_ratings_body(SeasonParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn top_performers_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .top_performers_body(SeasonParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn game_state_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .game_state_body(GameStateParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn players_wl_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .players_wl_body(SeasonParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn communication_index_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .communication_index_body(SeasonParams::new(season))
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }
}

impl Client {
    fn clone_core(&self) -> PyResult<Core> {
        let guard = self
            .inner
            .lock()
            .map_err(|_| PyRuntimeError::new_err("client lock"))?;
        Ok(guard.clone())
    }

    fn update(
        &self,
        change: impl FnOnce(Core) -> Result<Core, espn_sdk_core::Error>,
    ) -> PyResult<()> {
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

fn json_of<T: Serialize>(value: &T) -> PyResult<String> {
    serde_json::to_string(value).map_err(|_| PyRuntimeError::new_err("body is not JSON"))
}
