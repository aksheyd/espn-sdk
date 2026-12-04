use espn_sdk_core::{
    ActivityParams, BoxscoreParams, Client as Core, DraftParams, FreeAgentsParams, GameStateParams,
    LeagueParams, MatchupParams, MessageBoardParams, NflScoreboardParams, PlayerCardParams,
    PlayersParams, ProScheduleParams, ProTeamsParams, ProjectionsParams, RosterParams,
    ScoreboardParams, SeasonParams, StandingsParams, TeamsParams, TransactionsParams,
};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use serde::Serialize;

#[napi]
pub struct Client {
    inner: Core,
}

#[napi]
impl Client {
    #[napi(factory)]
    pub fn new(league_id: u32) -> Result<Self> {
        Ok(Self {
            inner: Core::new(league_id).map_err(napi_err)?,
        })
    }

    #[napi(factory)]
    pub fn public_client() -> Result<Self> {
        Ok(Self {
            inner: Core::public().map_err(napi_err)?,
        })
    }

    #[napi]
    pub fn with_cookies(&mut self, espn_s2: String, swid: String) -> Result<()> {
        self.inner = self
            .inner
            .clone()
            .with_cookies(&espn_s2, &swid)
            .map_err(napi_err)?;
        Ok(())
    }

    #[napi]
    pub async fn league_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .league_body(LeagueParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn teams_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .teams_body(TeamsParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn roster_body(&self, season: u16, scoring_period: u16) -> Result<String> {
        let body = self
            .inner
            .roster_body(RosterParams::new(season, scoring_period))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn scoreboard_body(&self, season: u16, scoring_period: u16) -> Result<String> {
        let body = self
            .inner
            .scoreboard_body(ScoreboardParams::new(season, scoring_period))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn boxscore_body(&self, season: u16, scoring_period: u16) -> Result<String> {
        let body = self
            .inner
            .boxscore_body(BoxscoreParams::new(season, scoring_period))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn draft_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .draft_body(DraftParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn players_body(
        &self,
        season: u16,
        scoring_period: u16,
        offset: u32,
    ) -> Result<String> {
        let body = self
            .inner
            .players_body(PlayersParams::new(season, scoring_period), offset)
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn free_agents_body(
        &self,
        season: u16,
        scoring_period: u16,
        offset: u32,
    ) -> Result<String> {
        let body = self
            .inner
            .free_agents_body(FreeAgentsParams::new(season, scoring_period), offset)
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn projections_body(
        &self,
        season: u16,
        scoring_period: u16,
        offset: u32,
    ) -> Result<String> {
        let body = self
            .inner
            .projections_body(ProjectionsParams::new(season, scoring_period), offset)
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn player_card_body(
        &self,
        season: u16,
        player_id: i64,
        scoring_period: u16,
    ) -> Result<String> {
        let body = self
            .inner
            .player_card_body(PlayerCardParams::new(season, player_id, scoring_period))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn transactions_body(
        &self,
        season: u16,
        start: u16,
        end: u16,
        scoring_period: u16,
    ) -> Result<String> {
        let body = self
            .inner
            .transactions_body(TransactionsParams::new(season, start, end), scoring_period)
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn activity_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .activity_body(ActivityParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn message_board_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .message_board_body(MessageBoardParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn pro_teams_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .pro_teams_body(ProTeamsParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn pro_schedule_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .pro_schedule_body(ProScheduleParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn nfl_scoreboard_body(&self, start: u32, end: u32) -> Result<String> {
        let params = NflScoreboardParams::new(start, end).map_err(napi_err)?;
        let body = self
            .inner
            .nfl_scoreboard_body(params)
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn matchup_body(&self, season: u16, matchup_period: u16) -> Result<String> {
        let body = self
            .inner
            .matchup_body(MatchupParams::new(season, matchup_period))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn history_standings_body(&self) -> Result<String> {
        let body = self
            .inner
            .history_standings_body()
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn current_scoreboard_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .current_scoreboard_body(SeasonParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn standings_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .standings_body(StandingsParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn live_scoring_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .live_scoring_body(SeasonParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn pending_transactions_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .pending_transactions_body(SeasonParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn positional_ratings_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .positional_ratings_body(SeasonParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn top_performers_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .top_performers_body(SeasonParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn game_state_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .game_state_body(GameStateParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn players_wl_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .players_wl_body(SeasonParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }

    #[napi]
    pub async fn communication_index_body(&self, season: u16) -> Result<String> {
        let body = self
            .inner
            .communication_index_body(SeasonParams::new(season))
            .await
            .map_err(napi_err)?;
        json_of(&body)
    }
}

fn json_of<T: Serialize>(value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(|_| Error::from_reason("body is not JSON"))
}

fn napi_err(err: espn_sdk_core::Error) -> Error {
    Error::from_reason(err.to_string())
}
