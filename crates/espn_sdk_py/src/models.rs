use espn_sdk_core::{
    BoxscoreParams, Client as Core, DraftParams, Error, LeagueParams, MessageBoardParams,
    NflScoreboardParams, PlayerCardParams, PlayersParams, ProScheduleParams, ProTeamsParams,
    RosterParams, ScoreboardParams, StandingsParams, TeamsParams,
};
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use serde::Serialize;
use std::future::Future;

use crate::errors::py_err;
use crate::params::{activity_params, player_filter, transactions_params};
use crate::Shared;

#[pyclass]
pub(crate) struct Models {
    client: Shared,
}

impl Models {
    pub(crate) fn new(client: Shared) -> Self {
        Self { client }
    }

    fn read<'py, T, F, Fut>(&self, py: Python<'py>, call: F) -> PyResult<Bound<'py, PyAny>>
    where
        T: Serialize,
        F: FnOnce(Core) -> Fut + Send + 'static,
        Fut: Future<Output = Result<T, Error>> + Send,
    {
        let core = self
            .client
            .lock()
            .map_err(|_| PyRuntimeError::new_err("client lock"))?
            .clone();
        pyo3_async_runtimes::tokio::future_into_py(py, async move {
            let text = json_of(&call(core).await.map_err(py_err)?)?;
            Python::attach(|py| {
                let model = py.import("json")?.call_method1("loads", (text,))?;
                Ok(model.unbind())
            })
        })
    }
}

#[pymethods]
impl Models {
    fn current_week<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move { c.current_week().await })
    }

    fn league<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.league(LeagueParams::new(season)).await
        })
    }

    fn teams<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.teams(TeamsParams::new(season)).await
        })
    }

    fn standings<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.standings(StandingsParams::new(season)).await
        })
    }

    fn roster_for_week<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.roster_for_week(RosterParams::new(season, scoring_period))
                .await
        })
    }

    fn scoreboard<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.scoreboard(ScoreboardParams::new(season, scoring_period))
                .await
        })
    }

    fn boxscores<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.boxscores(BoxscoreParams::new(season, scoring_period))
                .await
        })
    }

    fn draft<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.draft(DraftParams::new(season)).await
        })
    }

    #[allow(clippy::too_many_arguments)]
    #[pyo3(signature = (season, scoring_period, positions=None, nfl_teams=None, ids=None, name=None, sort=None, limit=None))]
    fn players<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
        positions: Option<Vec<String>>,
        nfl_teams: Option<Vec<String>>,
        ids: Option<Vec<i64>>,
        name: Option<String>,
        sort: Option<String>,
        limit: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            let filter = player_filter(positions, nfl_teams, ids, name, sort, limit)?;
            let params = PlayersParams::new(season, scoring_period).filter(filter);
            c.players(params).await
        })
    }

    #[allow(clippy::too_many_arguments)]
    #[pyo3(signature = (season, scoring_period, positions=None, nfl_teams=None, ids=None, name=None, sort=None, limit=None))]
    fn free_agents<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
        positions: Option<Vec<String>>,
        nfl_teams: Option<Vec<String>>,
        ids: Option<Vec<i64>>,
        name: Option<String>,
        sort: Option<String>,
        limit: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            let filter = player_filter(positions, nfl_teams, ids, name, sort, limit)?;
            let params = PlayersParams::new(season, scoring_period).filter(filter);
            c.free_agents(params).await
        })
    }

    #[allow(clippy::too_many_arguments)]
    #[pyo3(signature = (season, scoring_period, positions=None, nfl_teams=None, ids=None, name=None, sort=None, limit=None))]
    fn projections<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        scoring_period: u16,
        positions: Option<Vec<String>>,
        nfl_teams: Option<Vec<String>>,
        ids: Option<Vec<i64>>,
        name: Option<String>,
        sort: Option<String>,
        limit: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            let filter = player_filter(positions, nfl_teams, ids, name, sort, limit)?;
            let params = PlayersParams::new(season, scoring_period).filter(filter);
            c.projections(params).await
        })
    }

    fn player_card<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        player_id: i64,
        scoring_period: u16,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.player_card(PlayerCardParams::new(season, player_id, scoring_period))
                .await
        })
    }

    #[pyo3(signature = (season, start, end, types=None))]
    fn transactions<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        start: u16,
        end: u16,
        types: Option<Vec<String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.transactions(transactions_params(season, start, end, types)?)
                .await
        })
    }

    #[pyo3(signature = (season, limit=None))]
    fn recent_activity<'py>(
        &self,
        py: Python<'py>,
        season: u16,
        limit: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.recent_activity(activity_params(season, limit)).await
        })
    }

    fn message_board<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.message_board(MessageBoardParams::new(season)).await
        })
    }

    fn pro_teams<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.pro_teams(ProTeamsParams::new(season)).await
        })
    }

    fn pro_schedule<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.pro_schedule(ProScheduleParams::new(season)).await
        })
    }

    fn nfl_scoreboard<'py>(
        &self,
        py: Python<'py>,
        start: u32,
        end: u32,
    ) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.nfl_scoreboard(NflScoreboardParams::new(start, end)?)
                .await
        })
    }
}

fn json_of<T: Serialize>(value: &T) -> PyResult<String> {
    serde_json::to_string(value).map_err(|_| PyRuntimeError::new_err("body is not JSON"))
}
