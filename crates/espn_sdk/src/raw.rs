use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

use crate::client::{obj, players_filter, sort_owned, Client, Fetched};
use crate::de;
use crate::error::Error;
use crate::generated::paging;
use crate::generated::slots::PROJECTION_SLOTS;
use crate::generated::urls;
use crate::http::fantasy_filter;
use crate::models::params::MAX_TRANSACTION_WEEKS;
use crate::models::{
    ActivityParams, BoxscoreParams, DraftParams, FreeAgentsParams, LeagueParams,
    MessageBoardParams, NflScoreboardParams, PlayerCardParams, PlayersParams, ProScheduleParams,
    ProTeamsParams, ProjectionsParams, RosterParams, ScoreboardParams, TeamsParams,
    TransactionsParams,
};
use crate::payload;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum HistoryBody<T> {
    One(T),
    Many(Vec<T>),
}

pub type LeagueBody = HistoryBody<payload::League>;

impl<T> HistoryBody<T> {
    pub fn one(&self) -> Option<&T> {
        match self {
            Self::One(body) => Some(body),
            Self::Many(items) => items.first(),
        }
    }
}

impl Client {
    /// League settings, status, and draft.
    pub async fn league_body(&self, params: LeagueParams) -> Result<LeagueBody, Error> {
        self.league_read(
            params.season,
            &[
                urls::VIEW_SETTINGS,
                urls::VIEW_STATUS,
                urls::VIEW_DRAFT_DETAIL,
            ],
            &[],
            None,
        )
        .await
    }

    /// Teams, owners, records, and current rosters.
    pub async fn teams_body(
        &self,
        params: TeamsParams,
    ) -> Result<HistoryBody<payload::League>, Error> {
        self.league_read(
            params.season,
            &[urls::VIEW_TEAM, urls::VIEW_ROSTER],
            &[],
            None,
        )
        .await
    }

    /// Every team's roster in one week.
    pub async fn roster_body(
        &self,
        params: RosterParams,
    ) -> Result<HistoryBody<payload::League>, Error> {
        let extra = [(
            urls::QUERY_SCORING_PERIOD,
            params.scoring_period.to_string(),
        )];
        self.league_read(params.season, &[urls::VIEW_ROSTER], &extra, None)
            .await
    }

    /// Matchups and scores in one week.
    pub async fn scoreboard_body(
        &self,
        params: ScoreboardParams,
    ) -> Result<HistoryBody<payload::League>, Error> {
        let extra = [(
            urls::QUERY_SCORING_PERIOD,
            params.scoring_period.to_string(),
        )];
        self.league_read(params.season, &[urls::VIEW_MATCHUP_SCORE], &extra, None)
            .await
    }

    /// Matchups in one week, with each player's points.
    pub async fn boxscore_body(
        &self,
        params: BoxscoreParams,
    ) -> Result<HistoryBody<payload::League>, Error> {
        let extra = [(
            urls::QUERY_SCORING_PERIOD,
            params.scoring_period.to_string(),
        )];
        self.league_read(
            params.season,
            &[urls::VIEW_BOXSCORE, urls::VIEW_MATCHUP_SCORE],
            &extra,
            None,
        )
        .await
    }

    /// Draft picks and draft settings.
    pub async fn draft_body(
        &self,
        params: DraftParams,
    ) -> Result<HistoryBody<payload::League>, Error> {
        self.league_read(
            params.season,
            &[urls::VIEW_DRAFT_DETAIL, urls::VIEW_SETTINGS],
            &[],
            None,
        )
        .await
    }

    /// One page of players, starting at `offset`. The page is 500 players
    /// unless the filter sets a limit.
    pub async fn players_body(
        &self,
        params: PlayersParams,
        offset: u32,
    ) -> Result<HistoryBody<payload::KonaBody>, Error> {
        self.kona_body(&params, everyone_filter(), offset).await
    }

    /// One page of players on no team, starting at `offset`.
    pub async fn free_agents_body(
        &self,
        params: FreeAgentsParams,
        offset: u32,
    ) -> Result<HistoryBody<payload::KonaBody>, Error> {
        self.require_league()?;
        self.kona_body(&params, available_filter(), offset).await
    }

    /// One page of players with their projections, starting at `offset`.
    pub async fn projections_body(
        &self,
        params: ProjectionsParams,
        offset: u32,
    ) -> Result<HistoryBody<payload::KonaBody>, Error> {
        self.kona_body(&params, projections_filter(), offset).await
    }

    /// One player with stats for every week of the season.
    pub async fn player_card_body(
        &self,
        params: PlayerCardParams,
    ) -> Result<HistoryBody<payload::KonaBody>, Error> {
        let additional: Vec<String> = paging::PLAYER_CARD_STAT_PREFIXES
            .iter()
            .map(|prefix| format!("{prefix}{}", params.season))
            .collect();
        let filter = players_filter([
            (
                urls::FILTER_IDS,
                obj([(urls::VALUE, json!([params.player_id]))]),
            ),
            (
                urls::FILTER_STATS_TOP_PERIODS,
                obj([
                    (urls::VALUE, json!(paging::PLAYER_CARD_TOP_PERIODS)),
                    (urls::ADDITIONAL_VALUE, json!(additional)),
                ]),
            ),
        ]);
        let headers = fantasy_filter(&filter)?;
        let extra = [(
            urls::QUERY_SCORING_PERIOD,
            params.scoring_period.to_string(),
        )];
        let fetched = self
            .players_get(params.season, urls::VIEW_KONA_PLAYERCARD, &extra, headers)
            .await?;
        self.typed_history(fetched).await
    }

    /// Adds, drops, waivers, and trades in one week. The week must be
    /// inside `start` to `end`.
    pub async fn transactions_body(
        &self,
        params: TransactionsParams,
        scoring_period: u16,
    ) -> Result<HistoryBody<payload::League>, Error> {
        match params.week_count() {
            Some(n) if n > 0 && n <= MAX_TRANSACTION_WEEKS => {}
            _ => return Err(Error::InvalidWeekRange),
        }
        if scoring_period < params.start_scoring_period
            || scoring_period > params.end_scoring_period
        {
            return Err(Error::InvalidWeekRange);
        }
        let types = crate::wire::transaction::filter_types(&params.types);
        let filter = obj([(
            urls::FILTER_TRANSACTIONS,
            obj([(urls::FILTER_TYPE, obj([(urls::VALUE, json!(types))]))]),
        )]);
        let headers = fantasy_filter(&filter)?;
        let extra = [(urls::QUERY_SCORING_PERIOD, scoring_period.to_string())];
        let fetched = self
            .fantasy_get(
                params.season,
                &[urls::VIEW_TRANSACTIONS],
                &extra,
                Some(headers),
            )
            .await?;
        self.typed_history(fetched).await
    }

    /// The league's recent activity feed, newest first.
    pub async fn activity_body(
        &self,
        params: ActivityParams,
    ) -> Result<HistoryBody<payload::CommunicationBody>, Error> {
        let filter = obj([(
            urls::FILTER_TOPICS,
            obj([
                (
                    urls::FILTER_TYPE,
                    obj([(urls::VALUE, json!([urls::ACTIVITY_TYPE]))]),
                ),
                (urls::LIMIT, json!(params.limit)),
                (
                    urls::LIMIT_PER_MESSAGE_SET,
                    obj([(urls::VALUE, json!(paging::ACTIVITY_LIMIT_PER_MESSAGE_SET))]),
                ),
                (urls::OFFSET, json!(paging::KONA_EMPTY_OFFSET)),
                (urls::SORT_MESSAGE_DATE, sort_owned()),
            ]),
        )]);
        let fetched = self
            .communication_get(params.season, urls::VIEW_ACTIVITY, Some(filter))
            .await?;
        self.typed_history(fetched).await
    }

    /// The league's message board.
    pub async fn message_board_body(
        &self,
        params: MessageBoardParams,
    ) -> Result<HistoryBody<payload::CommunicationBody>, Error> {
        let fetched = self
            .communication_get(params.season, urls::VIEW_MESSAGE_BOARD, None)
            .await?;
        self.typed_history(fetched).await
    }

    /// NFL teams, with bye weeks and games.
    pub async fn pro_teams_body(
        &self,
        params: ProTeamsParams,
    ) -> Result<payload::SeasonBody, Error> {
        self.season_body(params.season).await
    }

    /// The NFL season schedule. The same body as the pro teams read.
    pub async fn pro_schedule_body(
        &self,
        params: ProScheduleParams,
    ) -> Result<payload::SeasonBody, Error> {
        self.season_body(params.season).await
    }

    /// NFL games in an inclusive YYYYMMDD window. ESPN often fails on a
    /// window longer than about a week.
    pub async fn nfl_scoreboard_body(
        &self,
        params: NflScoreboardParams,
    ) -> Result<payload::NflScoreboard, Error> {
        let params = NflScoreboardParams::new(params.start, params.end)?;
        let mut url = self.http.site_url(urls::NFL_GAMES)?;
        let dates = format!("{}-{}", params.start, params.end);
        url.query_pairs_mut().append_pair(urls::QUERY_DATES, &dates);
        let got = self.http.get(url, self.cookies.as_ref(), None).await?;
        let fetched = Fetched {
            bytes: got.bytes,
            player_count: got.player_count,
            history: false,
        };
        let (value, _) = self.parse_value(fetched).await?;
        decode_typed(value, "nfl scoreboard")
    }

    pub(crate) async fn league_read<T: DeserializeOwned + Send + 'static>(
        &self,
        season: u16,
        views: &[&str],
        extra: &[(&str, String)],
        headers: Option<reqwest::header::HeaderMap>,
    ) -> Result<HistoryBody<T>, Error> {
        let fetched = self.fantasy_get(season, views, extra, headers).await?;
        self.typed_history(fetched).await
    }

    /// One page of players, and the number ESPN says match the filter.
    pub(crate) async fn kona_page_body(
        &self,
        params: &PlayersParams,
        mut filter: Value,
        limit: u32,
        offset: u32,
    ) -> Result<(HistoryBody<payload::KonaBody>, Option<u32>), Error> {
        let players = filter
            .get_mut(urls::FILTER_PLAYERS)
            .and_then(Value::as_object_mut)
            .ok_or_else(|| Error::decode("kona filter missing players"))?;
        params
            .filter
            .apply(players, params.season, params.scoring_period)?;
        players.insert(urls::LIMIT.into(), json!(limit));
        players.insert(urls::OFFSET.into(), json!(offset));
        let headers = fantasy_filter(&filter)?;
        let extra = [(
            urls::QUERY_SCORING_PERIOD,
            params.scoring_period.to_string(),
        )];
        let fetched = self
            .players_get(params.season, urls::VIEW_KONA_PLAYER_INFO, &extra, headers)
            .await?;
        let player_count = fetched.player_count;
        let body = self.typed_history(fetched).await?;
        Ok((body, player_count))
    }

    pub(crate) async fn kona_ids_body(
        &self,
        season: u16,
        ids: &[i64],
    ) -> Result<HistoryBody<payload::KonaBody>, Error> {
        let filter = players_filter([
            (urls::FILTER_IDS, obj([(urls::VALUE, json!(ids))])),
            (urls::LIMIT, json!(self.page_limit)),
        ]);
        let headers = fantasy_filter(&filter)?;
        let fetched = self
            .fantasy_get(season, &[urls::VIEW_KONA_PLAYER_INFO], &[], Some(headers))
            .await?;
        self.typed_history(fetched).await
    }

    async fn kona_body(
        &self,
        params: &PlayersParams,
        filter: Value,
        offset: u32,
    ) -> Result<HistoryBody<payload::KonaBody>, Error> {
        let limit = params.filter.limit.unwrap_or(self.page_limit);
        let (body, _) = self.kona_page_body(params, filter, limit, offset).await?;
        Ok(body)
    }

    async fn season_body(&self, season: u16) -> Result<payload::SeasonBody, Error> {
        let fetched = self.season_get(season).await?;
        let (value, _) = self.parse_value(fetched).await?;
        decode_typed(value, "season")
    }

    pub(crate) async fn typed_history<T>(&self, fetched: Fetched) -> Result<HistoryBody<T>, Error>
    where
        T: DeserializeOwned + Send + 'static,
    {
        let (value, history) = self.parse_value(fetched).await?;
        tokio::task::spawn_blocking(move || history_body(value, history))
            .await
            .map_err(|_| Error::Request)?
    }
}

pub(crate) fn everyone_filter() -> Value {
    players_filter([])
}

pub(crate) fn available_filter() -> Value {
    players_filter([(
        urls::FILTER_STATUS,
        obj([(
            urls::VALUE,
            json!([urls::STATUS_FREEAGENT, urls::STATUS_WAIVERS]),
        )]),
    )])
}

pub(crate) fn projections_filter() -> Value {
    players_filter([
        (
            urls::FILTER_STATUS,
            obj([(
                urls::VALUE,
                json!([
                    urls::STATUS_FREEAGENT,
                    urls::STATUS_WAIVERS,
                    urls::STATUS_ONTEAM
                ]),
            )]),
        ),
        (
            urls::FILTER_SLOT_IDS,
            obj([(urls::VALUE, json!(PROJECTION_SLOTS))]),
        ),
    ])
}

fn history_body<T: DeserializeOwned>(value: Value, history: bool) -> Result<HistoryBody<T>, Error> {
    if history {
        let items: Vec<T> = decode_typed(value, "history")?;
        if items.is_empty() {
            return Err(Error::decode("history body is an empty array"));
        }
        Ok(HistoryBody::Many(items))
    } else if value.is_array() {
        Err(Error::decode("modern body is not an object"))
    } else {
        Ok(HistoryBody::One(decode_typed(value, "body")?))
    }
}

pub(crate) fn decode_typed<T: DeserializeOwned>(value: Value, what: &str) -> Result<T, Error> {
    de::from_value(&value, what)
}
