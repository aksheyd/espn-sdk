use reqwest::header::HeaderMap;
use reqwest::Url;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use crate::client::{fill_path, map_blocking, obj, one_body, sort_owned, Client, Fetched};
use crate::error::Error;
use crate::generated::{paging, urls};
use crate::http::fantasy_filter;
use crate::models::{
    GameStateParams, MatchupParams, SeasonParams, SeasonWeek, StandingsParams, Team,
};
use crate::payload;
use crate::raw::{decode_typed, HistoryBody};
use crate::wire::{self, require};

fn schedule_filter(key: &'static str, value: Value) -> Result<HeaderMap, Error> {
    fantasy_filter(&obj([(
        urls::FILTER_SCHEDULE,
        obj([(key, obj([(urls::VALUE, value)]))]),
    )]))
}

fn current_period_filter() -> Result<HeaderMap, Error> {
    schedule_filter(urls::FILTER_CURRENT_MATCHUP_PERIOD, json!(true))
}

fn topic_page() -> Value {
    obj([
        (urls::LIMIT, json!(paging::ACTIVITY_DEFAULT_LIMIT)),
        (
            urls::LIMIT_PER_MESSAGE_SET,
            obj([(urls::VALUE, json!(paging::ACTIVITY_LIMIT_PER_MESSAGE_SET))]),
        ),
        (urls::OFFSET, json!(paging::KONA_EMPTY_OFFSET)),
        (urls::SORT_MESSAGE_DATE, sort_owned()),
    ])
}

impl Client {
    /// Matchups in one matchup period, with rosters.
    pub async fn matchup_body(
        &self,
        params: MatchupParams,
    ) -> Result<HistoryBody<payload::League>, Error> {
        let headers = schedule_filter(
            urls::FILTER_MATCHUP_PERIOD_IDS,
            json!([params.matchup_period]),
        )?;
        self.league_read(params.season, &[urls::VIEW_MATCHUP], &[], Some(headers))
            .await
    }

    /// The current matchups, with live scores, projections, and win chances.
    pub async fn current_scoreboard_body(
        &self,
        params: SeasonParams,
    ) -> Result<HistoryBody<payload::League>, Error> {
        let headers = current_period_filter()?;
        self.league_read(params.season, &[urls::VIEW_SCOREBOARD], &[], Some(headers))
            .await
    }

    /// Standings, with playoff odds.
    pub async fn standings_body(
        &self,
        params: StandingsParams,
    ) -> Result<HistoryBody<payload::League>, Error> {
        self.league_read(params.season, &[urls::VIEW_STANDINGS], &[], None)
            .await
    }

    /// ESPN's live scoring view of the league.
    pub async fn live_scoring_body(
        &self,
        params: SeasonParams,
    ) -> Result<HistoryBody<payload::League>, Error> {
        self.league_read(params.season, &[urls::VIEW_LIVE_SCORING], &[], None)
            .await
    }

    /// Waiver claims and trades that are not processed yet.
    pub async fn pending_transactions_body(
        &self,
        params: SeasonParams,
    ) -> Result<HistoryBody<payload::League>, Error> {
        self.league_read(params.season, &[urls::VIEW_PENDING_TRANSACTIONS], &[], None)
            .await
    }

    /// How many points each NFL team gives up to each position.
    pub async fn positional_ratings_body(
        &self,
        params: SeasonParams,
    ) -> Result<HistoryBody<payload::League>, Error> {
        self.league_read(params.season, &[urls::VIEW_POSITIONAL_RATINGS], &[], None)
            .await
    }

    /// ESPN's top performers view for the current matchup.
    pub async fn top_performers_body(
        &self,
        params: SeasonParams,
    ) -> Result<HistoryBody<payload::League>, Error> {
        let headers = current_period_filter()?;
        self.league_read(
            params.season,
            &[urls::VIEW_TOP_PERFORMERS],
            &[],
            Some(headers),
        )
        .await
    }

    /// Final standings for every past season of the league.
    pub async fn history_standings_body(&self) -> Result<Vec<payload::League>, Error> {
        let league_id = self.require_league()?;
        let mut url = self
            .http
            .fantasy_url(&fill_path(urls::HISTORY_LEAGUE, 0, league_id))?;
        url.query_pairs_mut()
            .append_pair(urls::QUERY_VIEW, urls::VIEW_HISTORY_STANDINGS);
        let seasons: Vec<payload::League> = self.decoded(url, None, "history standings").await?;
        if seasons.is_empty() {
            return Err(Error::decode("history body is an empty array"));
        }
        Ok(seasons)
    }

    /// ESPN's fantasy football game: the season and week it is in now. Needs
    /// no league, cookies, or season.
    pub async fn game_body(&self) -> Result<payload::Game, Error> {
        let url = self.http.fantasy_url(urls::GAME)?;
        self.decoded(url, None, "game").await
    }

    /// The season and scoring period ESPN is in now, ready to pass to a week
    /// read such as [`Client::scoreboard`].
    pub async fn current_week(&self) -> Result<SeasonWeek, Error> {
        let game = self.game_body().await?;
        let period = game
            .current_season
            .and_then(|season| season.current_scoring_period)
            .and_then(|period| period.id);
        Ok(SeasonWeek::new(
            require(game.current_season_id, "game.currentSeasonId")?,
            require(period, "game.currentSeason.currentScoringPeriod.id")?,
        ))
    }

    /// ESPN's game settings for a season. Needs no league.
    pub async fn game_state_body(
        &self,
        params: GameStateParams,
    ) -> Result<payload::GameState, Error> {
        let mut url = self
            .http
            .fantasy_url(&fill_path(urls::SEASON, params.season, 0))?;
        url.query_pairs_mut()
            .append_pair(urls::QUERY_VIEW, urls::VIEW_GAME_STATE);
        self.decoded(url, None, "game state").await
    }

    /// Every active player's name, team, and position, in one short list.
    /// Needs no league.
    pub async fn players_wl_body(&self, params: SeasonParams) -> Result<payload::PlayersWl, Error> {
        let mut url = self
            .http
            .fantasy_url(&fill_path(urls::SEASON_PLAYERS, params.season, 0))?;
        url.query_pairs_mut()
            .append_pair(
                urls::QUERY_SCORING_PERIOD,
                &paging::PLAYERS_WL_SCORING_PERIOD.to_string(),
            )
            .append_pair(urls::QUERY_VIEW, urls::VIEW_PLAYERS_WL);
        let headers = fantasy_filter(&obj([(
            urls::FILTER_ACTIVE,
            obj([(urls::VALUE, json!(true))]),
        )]))?;
        self.decoded(url, Some(headers), "players_wl").await
    }

    /// The first page of the message board, notes, and polls.
    pub async fn communication_index_body(
        &self,
        params: SeasonParams,
    ) -> Result<HistoryBody<payload::CommunicationBody>, Error> {
        let filter = obj([
            (urls::FILTER_TOPICS, topic_page()),
            (
                urls::FILTER_TOPICS_BY_TYPE,
                obj([
                    (urls::TOPIC_TYPE_MESSAGE_BOARD, topic_page()),
                    (urls::TOPIC_TYPE_NOTE, topic_page()),
                    (urls::TOPIC_TYPE_POLL, topic_page()),
                ]),
            ),
        ]);
        let fetched = self
            .communication_get(params.season, urls::VIEW_COMMUNICATION_INDEX, Some(filter))
            .await?;
        self.typed_history(fetched).await
    }

    /// Teams in playoff seed order.
    pub async fn standings(&self, params: StandingsParams) -> Result<Vec<Team>, Error> {
        let raw = one_body(self.standings_body(params).await?)?;
        let mut teams = map_blocking(move || wire::team::teams_from_payload(raw)).await?;
        teams.sort_by_key(|t| (t.playoff_seed.unwrap_or(u32::MAX), t.id));
        Ok(teams)
    }

    async fn decoded<T: DeserializeOwned>(
        &self,
        url: Url,
        headers: Option<HeaderMap>,
        what: &str,
    ) -> Result<T, Error> {
        let got = self.http.get(url, self.cookies.as_ref(), headers).await?;
        let fetched = Fetched {
            bytes: got.bytes,
            player_count: got.player_count,
            history: false,
        };
        let (value, _) = self.parse_value(fetched).await?;
        decode_typed(value, what)
    }
}
