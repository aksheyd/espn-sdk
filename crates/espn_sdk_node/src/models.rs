use espn_sdk_core::{
    BoxscoreParams, DraftParams, LeagueParams, MessageBoardParams, NflScoreboardParams,
    PlayerCardParams, ProScheduleParams, ProTeamsParams, RosterParams, ScoreboardParams,
    StandingsParams, TeamsParams,
};
use napi_derive::napi;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::errors::Read;
use crate::{activity_params, players_params, transactions_params, PlayerFilter, Shared};

#[napi]
pub struct Models {
    client: Shared,
}

#[napi]
impl Models {
    #[napi(ts_return_type = "Promise<SeasonWeek>")]
    pub async fn current_week(&self) -> Read<Value> {
        model_of(self.client.core().current_week().await)
    }

    #[napi(ts_return_type = "Promise<League>")]
    pub async fn league(&self, season: u16) -> Read<Value> {
        model_of(self.client.core().league(LeagueParams::new(season)).await)
    }

    #[napi(ts_return_type = "Promise<Team[]>")]
    pub async fn teams(&self, season: u16) -> Read<Value> {
        model_of(self.client.core().teams(TeamsParams::new(season)).await)
    }

    #[napi(ts_return_type = "Promise<Team[]>")]
    pub async fn standings(&self, season: u16) -> Read<Value> {
        model_of(
            self.client
                .core()
                .standings(StandingsParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<TeamRoster[]>")]
    pub async fn roster_for_week(&self, season: u16, scoring_period: u16) -> Read<Value> {
        model_of(
            self.client
                .core()
                .roster_for_week(RosterParams::new(season, scoring_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<Matchup[]>")]
    pub async fn scoreboard(&self, season: u16, scoring_period: u16) -> Read<Value> {
        model_of(
            self.client
                .core()
                .scoreboard(ScoreboardParams::new(season, scoring_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<Boxscore[]>")]
    pub async fn boxscores(&self, season: u16, scoring_period: u16) -> Read<Value> {
        model_of(
            self.client
                .core()
                .boxscores(BoxscoreParams::new(season, scoring_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<Draft>")]
    pub async fn draft(&self, season: u16) -> Read<Value> {
        model_of(self.client.core().draft(DraftParams::new(season)).await)
    }

    #[napi(ts_return_type = "Promise<Player[]>")]
    pub async fn players(
        &self,
        season: u16,
        scoring_period: u16,
        filter: Option<PlayerFilter>,
    ) -> Read<Value> {
        let read = async {
            let params = players_params(season, scoring_period, filter)?;
            self.client.core().players(params).await
        };
        model_of(read.await)
    }

    #[napi(ts_return_type = "Promise<Player[]>")]
    pub async fn free_agents(
        &self,
        season: u16,
        scoring_period: u16,
        filter: Option<PlayerFilter>,
    ) -> Read<Value> {
        let read = async {
            let params = players_params(season, scoring_period, filter)?;
            self.client.core().free_agents(params).await
        };
        model_of(read.await)
    }

    #[napi(ts_return_type = "Promise<Projection[]>")]
    pub async fn projections(
        &self,
        season: u16,
        scoring_period: u16,
        filter: Option<PlayerFilter>,
    ) -> Read<Value> {
        let read = async {
            let params = players_params(season, scoring_period, filter)?;
            self.client.core().projections(params).await
        };
        model_of(read.await)
    }

    #[napi(ts_return_type = "Promise<PlayerCard>")]
    pub async fn player_card(
        &self,
        season: u16,
        player_id: i64,
        scoring_period: u16,
    ) -> Read<Value> {
        model_of(
            self.client
                .core()
                .player_card(PlayerCardParams::new(season, player_id, scoring_period))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<Transaction[]>")]
    pub async fn transactions(
        &self,
        season: u16,
        start: u16,
        end: u16,
        types: Option<Vec<String>>,
    ) -> Read<Value> {
        let read = async {
            let params = transactions_params(season, start, end, types)?;
            self.client.core().transactions(params).await
        };
        model_of(read.await)
    }

    #[napi(ts_return_type = "Promise<ActivityTopic[]>")]
    pub async fn recent_activity(&self, season: u16, limit: Option<u32>) -> Read<Value> {
        model_of(
            self.client
                .core()
                .recent_activity(activity_params(season, limit))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<MessageTopic[]>")]
    pub async fn message_board(&self, season: u16) -> Read<Value> {
        model_of(
            self.client
                .core()
                .message_board(MessageBoardParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<ProTeam[]>")]
    pub async fn pro_teams(&self, season: u16) -> Read<Value> {
        model_of(
            self.client
                .core()
                .pro_teams(ProTeamsParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<ProSchedule>")]
    pub async fn pro_schedule(&self, season: u16) -> Read<Value> {
        model_of(
            self.client
                .core()
                .pro_schedule(ProScheduleParams::new(season))
                .await,
        )
    }

    #[napi(ts_return_type = "Promise<NflScoreboard>")]
    pub async fn nfl_scoreboard(&self, start: u32, end: u32) -> Read<Value> {
        let read = async {
            let params = NflScoreboardParams::new(start, end)?;
            self.client.core().nfl_scoreboard(params).await
        };
        model_of(read.await)
    }
}

impl Models {
    pub(crate) fn new(client: Shared) -> Self {
        Self { client }
    }
}

fn model_of<T: Serialize>(read: Result<T, espn_sdk_core::Error>) -> Read<Value> {
    Read(read.and_then(|model| {
        serde_json::to_value(&model)
            .map(camel_keys)
            .map_err(|_| espn_sdk_core::Error::Request)
    }))
}

fn camel_keys(value: Value) -> Value {
    match value {
        Value::Array(items) => items.into_iter().map(camel_keys).collect(),
        Value::Object(fields) => fields
            .into_iter()
            .map(|(key, value)| (camel(&key), camel_keys(value)))
            .collect::<Map<_, _>>()
            .into(),
        other => other,
    }
}

fn camel(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    let mut upper = false;
    for c in key.chars() {
        if c == '_' {
            upper = true;
        } else if std::mem::take(&mut upper) {
            out.push(c.to_ascii_uppercase());
        } else {
            out.push(c);
        }
    }
    out
}
