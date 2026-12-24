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

#[pyclass(module = "espn_sdk")]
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
    /// The season and week ESPN is in now. Needs no league.
    fn current_week<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move { c.current_week().await })
    }

    /// League settings, status, scoring, roster slots, and draft picks.
    fn league<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.league(LeagueParams::new(season)).await
        })
    }

    /// Teams, owners, records, and current rosters.
    fn teams<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.teams(TeamsParams::new(season)).await
        })
    }

    /// Teams in playoff seed order.
    fn standings<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.standings(StandingsParams::new(season)).await
        })
    }

    /// Every team's roster in one week.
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

    /// Matchups and scores in one week.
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

    /// Matchups in one week, with each player's points and projection.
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

    /// Draft picks, with the player for each.
    fn draft<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.draft(DraftParams::new(season)).await
        })
    }

    /// Every player ESPN lists, or those the filter picks. Reads as many
    /// pages as it takes.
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

    /// Players on no team, or those the filter picks. Needs a league.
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

    /// Players with a projection for one week.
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

    /// One player with stats for every week of the season.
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

    /// Adds, drops, waivers, and trades from week `start` to week `end`.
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

    /// The league's recent activity feed, newest first.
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

    /// The league's message board.
    fn message_board<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.message_board(MessageBoardParams::new(season)).await
        })
    }

    /// NFL teams and their bye weeks. Needs no league.
    fn pro_teams<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.pro_teams(ProTeamsParams::new(season)).await
        })
    }

    /// NFL teams and games for a season. Needs no league.
    fn pro_schedule<'py>(&self, py: Python<'py>, season: u16) -> PyResult<Bound<'py, PyAny>> {
        self.read(py, move |c| async move {
            c.pro_schedule(ProScheduleParams::new(season)).await
        })
    }

    /// NFL games in an inclusive YYYYMMDD window of up to 366 days, with
    /// scores and odds. Needs no league.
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
