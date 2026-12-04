use std::sync::Mutex;

use espn_sdk_core::{
    ActivityParams, BoxscoreParams, Client as Core, DraftParams, FreeAgentsParams, GameStateParams,
    LeagueParams, MatchupParams, MessageBoardParams, NflScoreboardParams, PlayerCardParams,
    PlayersParams, ProScheduleParams, ProTeamsParams, ProjectionsParams, RosterParams,
    ScoreboardParams, SeasonParams, StandingsParams, TeamsParams, TransactionsParams,
};
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use serde::Serialize;

#[pyclass]
struct Client {
    inner: Mutex<Core>,
}

#[pymethods]
impl Client {
    #[staticmethod]
    fn new(league_id: u32) -> PyResult<Self> {
        let core = Core::new(league_id).map_err(py_err)?;
        Ok(Self {
            inner: Mutex::new(core),
        })
    }

    #[staticmethod]
    fn public() -> PyResult<Self> {
        let core = Core::public().map_err(py_err)?;
        Ok(Self {
            inner: Mutex::new(core),
        })
    }

    fn with_cookies(&self, espn_s2: &str, swid: &str) -> PyResult<()> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| PyRuntimeError::new_err("client lock"))?;
        let next = guard.clone().with_cookies(espn_s2, swid).map_err(py_err)?;
        *guard = next;
        Ok(())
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

    fn players_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
        offset: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .players_body(PlayersParams::new(season, scoring_period), offset)
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn free_agents_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
        offset: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .free_agents_body(FreeAgentsParams::new(season, scoring_period), offset)
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn projections_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
        offset: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .projections_body(ProjectionsParams::new(season, scoring_period), offset)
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

    fn transactions_body<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        start: u16,
        end: u16,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .transactions_body(TransactionsParams::new(season, start, end), scoring_period)
                .await
                .map_err(py_err)?;
            json_of(&body)
        })
    }

    fn activity_body<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        let client = self.clone_core()?;
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let body = client
                .activity_body(ActivityParams::new(season))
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
}

#[pymodule]
fn espn_sdk(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Client>()?;
    Ok(())
}

fn json_of<T: Serialize>(value: &T) -> PyResult<String> {
    serde_json::to_string(value).map_err(|_| PyRuntimeError::new_err("body is not JSON"))
}

fn py_err(err: espn_sdk_core::Error) -> PyErr {
    PyRuntimeError::new_err(err.to_string())
}
