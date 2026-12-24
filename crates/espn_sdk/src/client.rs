use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{json, Map, Value};
use tokio::sync::Semaphore;

use crate::cookies::Cookies;
use crate::error::Error;
use crate::generated::paging;
use crate::generated::{urls, Scoring};
use crate::http::Http;
use crate::models::params::MAX_TRANSACTION_WEEKS;
use crate::models::{
    ActivityParams, ActivityTopic, Boxscore, BoxscoreParams, Draft, DraftParams, FreeAgentsParams,
    League, LeagueParams, MessageBoardParams, MessageTopic, NflScoreboard, NflScoreboardParams,
    Player, PlayerCard, PlayerCardParams, PlayersParams, ProSchedule, ProScheduleParams, ProTeam,
    ProTeamsParams, Projection, ProjectionsParams, RosterParams, ScoreboardParams, Team,
    TeamRoster, TeamsParams, Transaction, TransactionsParams,
};
use crate::raw::{available_filter, everyone_filter, projections_filter};
use crate::wire;

pub(crate) fn one_body<T>(body: crate::HistoryBody<T>) -> Result<T, Error> {
    match body {
        crate::HistoryBody::One(item) => Ok(item),
        crate::HistoryBody::Many(mut items) => {
            if items.is_empty() {
                Err(Error::decode("history body is an empty array"))
            } else {
                Ok(items.swap_remove(0))
            }
        }
    }
}

pub(crate) async fn map_blocking<T, F>(f: F) -> Result<T, Error>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, Error> + Send + 'static,
{
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|_| Error::Request)?
}

pub(crate) fn fill_path(template: &str, season: u16, league_id: u32) -> String {
    template
        .replace("{season}", &season.to_string())
        .replace("{league_id}", &league_id.to_string())
}

pub(crate) fn is_history(season: u16) -> bool {
    season < paging::MODERN_SEASON
}

pub(crate) fn obj(entries: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect::<Map<String, Value>>(),
    )
}

pub(crate) fn sort_owned() -> Value {
    obj([
        (urls::SORT_PRIORITY, json!(paging::SORT_PRIORITY_PRIMARY)),
        (urls::SORT_ASC, json!(paging::SORT_ASC_OWNED)),
    ])
}

pub(crate) fn players_filter(fields: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
    let mut fields: Vec<(&'static str, Value)> = fields.into_iter().collect();
    fields.push((urls::SORT_PERC_OWNED, sort_owned()));
    obj([(urls::FILTER_PLAYERS, obj(fields))])
}

/// Read client for ESPN fantasy football.
///
/// The library never reads the environment. Cookies stay in memory and are
/// sent only to the fantasy reads and communication origins.
#[derive(Clone, Debug)]
pub struct Client {
    pub(crate) http: Http,
    pub(crate) league_id: Option<u32>,
    pub(crate) cookies: Option<Cookies>,
    pub(crate) scoring: Scoring,
    pub(crate) page_limit: u32,
    pub(crate) max_pages: u32,
    pub(crate) sent: Option<Sent>,
}

/// Where [`Client::text`] keeps the last body that parsed.
pub(crate) type Sent = Arc<Mutex<Option<Vec<u8>>>>;

pub(crate) struct Fetched {
    pub(crate) bytes: Vec<u8>,
    pub(crate) player_count: Option<u32>,
    pub(crate) history: bool,
}

impl Client {
    /// A client bound to `league_id`.
    pub fn new(league_id: u32) -> Result<Self, Error> {
        Ok(Self {
            http: Http::production()?,
            league_id: Some(league_id),
            cookies: None,
            scoring: Scoring::Ppr,
            page_limit: paging::PAGE_LIMIT,
            max_pages: paging::MAX_PAGES,
            sent: None,
        })
    }

    /// A client with no league. Use for NFL data and for player stats and
    /// projections under ESPN's default scoring. A read that needs a league
    /// fails with [`Error::MissingLeagueId`].
    pub fn public() -> Result<Self, Error> {
        Ok(Self {
            http: Http::production()?,
            league_id: None,
            cookies: None,
            scoring: Scoring::Ppr,
            page_limit: paging::PAGE_LIMIT,
            max_pages: paging::MAX_PAGES,
            sent: None,
        })
    }

    /// Store cookies. An empty pair is a no-op and does not clear. Invalid
    /// values leave the stored cookies unchanged.
    pub fn set_cookies(&mut self, espn_s2: &str, swid: &str) -> Result<(), Error> {
        if espn_s2.is_empty() && swid.is_empty() {
            return Ok(());
        }
        let parsed = Cookies::parse(espn_s2, swid)?;
        self.cookies = Some(parsed);
        Ok(())
    }

    /// Builder that requires a valid pair. Empty or invalid is an error.
    pub fn with_cookies(mut self, espn_s2: &str, swid: &str) -> Result<Self, Error> {
        self.cookies = Some(Cookies::parse(espn_s2, swid)?);
        Ok(self)
    }

    /// Send every request through an `http` or `https` proxy, such as
    /// `http://user:pass@host:8080`. Without this call the client connects
    /// directly and ignores proxy environment variables.
    pub fn with_proxy(mut self, proxy: &str) -> Result<Self, Error> {
        self.http = self.http.with_proxy(proxy)?;
        Ok(self)
    }

    /// How many times one request is retried after a brief failure. The default
    /// is 2. `0` turns retries off.
    ///
    /// Retried: a failed connection, a broken response, HTTP 502, 503, and 504,
    /// and HTTP 429 when ESPN sends `Retry-After`. A wait over 10 seconds is
    /// not taken; the error is returned instead.
    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.http.max_retries = max_retries;
        self
    }

    /// Which of ESPN's default scorings a client with no league reads players
    /// under. The default is [`Scoring::Ppr`]. A client with a league always
    /// uses that league's own scoring.
    pub fn with_scoring(mut self, scoring: Scoring) -> Self {
        self.scoring = scoring;
        self
    }

    /// Set the scoring from its name, `standard` or `ppr`.
    pub fn with_scoring_name(self, name: &str) -> Result<Self, Error> {
        let scoring = Scoring::from_espn(name).ok_or(Error::InvalidScoring)?;
        Ok(self.with_scoring(scoring))
    }

    /// Run one `*_body` read and return the JSON text ESPN sent, unchanged.
    /// The body still has its known fields type-checked first, so a read that
    /// fails here fails the same way without this call.
    ///
    /// ```no_run
    /// # async fn run(client: espn_sdk::Client) -> Result<(), espn_sdk::Error> {
    /// let params = espn_sdk::LeagueParams::new(2025);
    /// let json: String = client.text(|c| async move { c.league_body(params).await }).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn text<T, F, Fut>(&self, read: F) -> Result<String, Error>
    where
        F: FnOnce(Self) -> Fut,
        Fut: Future<Output = Result<T, Error>>,
    {
        let sent = Sent::default();
        let mut client = self.clone();
        client.sent = Some(Arc::clone(&sent));
        read(client).await?;
        let bytes = sent.lock().unwrap_or_else(PoisonError::into_inner).take();
        bytes
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .ok_or_else(|| Error::decode("response is not JSON"))
    }

    pub fn has_cookies(&self) -> bool {
        self.cookies.is_some()
    }

    pub fn league_id(&self) -> Option<u32> {
        self.league_id
    }

    pub(crate) fn require_league(&self) -> Result<u32, Error> {
        self.league_id.ok_or(Error::MissingLeagueId)
    }

    /// Settings, status, scoring items, roster slots, schedule, draft detail.
    pub async fn league(&self, params: LeagueParams) -> Result<League, Error> {
        let body = self.league_body(params).await?;
        let raw = body
            .one()
            .cloned()
            .ok_or_else(|| Error::decode("history body is an empty array"))?;
        tokio::task::spawn_blocking(move || wire::league::league_from_payload(raw))
            .await
            .map_err(|_| Error::Request)?
    }

    pub async fn teams(&self, params: TeamsParams) -> Result<Vec<Team>, Error> {
        let raw = one_body(self.teams_body(params).await?)?;
        map_blocking(move || wire::team::teams_from_payload(raw)).await
    }

    pub async fn roster_for_week(&self, params: RosterParams) -> Result<Vec<TeamRoster>, Error> {
        let raw = one_body(self.roster_body(params).await?)?;
        map_blocking(move || wire::team::rosters_from_payload(raw)).await
    }

    pub async fn scoreboard(
        &self,
        params: ScoreboardParams,
    ) -> Result<Vec<crate::models::Matchup>, Error> {
        let raw = one_body(self.scoreboard_body(params).await?)?;
        map_blocking(move || wire::matchup::scoreboard_from_payload(raw, params.scoring_period))
            .await
    }

    pub async fn boxscores(&self, params: BoxscoreParams) -> Result<Vec<Boxscore>, Error> {
        let raw = one_body(self.boxscore_body(params).await?)?;
        map_blocking(move || {
            wire::matchup::boxscores_from_payload(raw, params.season, params.scoring_period)
        })
        .await
    }

    pub async fn draft(&self, params: DraftParams) -> Result<Draft, Error> {
        let raw = one_body(self.draft_body(params).await?)?;
        let mut draft = map_blocking(move || wire::draft::draft_from_payload(&raw)).await?;
        if draft.picks.is_empty() {
            return Ok(draft);
        }
        let mut ids: Vec<i64> = draft.picks.iter().map(|p| p.player_id).collect();
        ids.sort_unstable();
        ids.dedup();
        let players = self.players_by_ids(params.season, &ids).await?;
        wire::draft::attach_players(&mut draft, &players);
        Ok(draft)
    }

    pub async fn free_agents(&self, params: FreeAgentsParams) -> Result<Vec<Player>, Error> {
        self.require_league()?;
        self.kona_pages(&params, available_filter()).await
    }

    pub async fn players(&self, params: PlayersParams) -> Result<Vec<Player>, Error> {
        self.kona_pages(&params, everyone_filter()).await
    }

    pub async fn pro_teams(&self, params: ProTeamsParams) -> Result<Vec<ProTeam>, Error> {
        let raw = self.pro_teams_body(params).await?;
        map_blocking(move || wire::pro::pro_teams_from_payload(raw)).await
    }

    pub async fn pro_schedule(&self, params: ProScheduleParams) -> Result<ProSchedule, Error> {
        let raw = self.pro_schedule_body(params).await?;
        map_blocking(move || wire::pro::pro_schedule_from_payload(raw, params.season)).await
    }

    /// NFL games in an inclusive YYYYMMDD window. Validated before HTTP.
    /// Cookies are never sent (`site.api`).
    pub async fn nfl_scoreboard(
        &self,
        params: NflScoreboardParams,
    ) -> Result<NflScoreboard, Error> {
        let params = NflScoreboardParams::new(params.start, params.end)?;
        let raw = self.nfl_scoreboard_body(params).await?;
        map_blocking(move || wire::nfl::scoreboard_from_payload(raw, params.start, params.end))
            .await
    }

    /// `mTransactions2` over an inclusive scoring-period range.
    /// Default type filter: FREEAGENT, WAIVER, WAIVER_ERROR, TRADE_ACCEPT.
    /// Independent weeks run with bounded concurrency.
    pub async fn transactions(
        &self,
        params: TransactionsParams,
    ) -> Result<Vec<Transaction>, Error> {
        match params.week_count() {
            Some(n) if n > 0 && n <= MAX_TRANSACTION_WEEKS => {}
            _ => return Err(Error::InvalidWeekRange),
        }
        let sem = Arc::new(Semaphore::new(
            paging::TRANSACTION_CONCURRENCY.max(1) as usize
        ));
        let mut set = tokio::task::JoinSet::new();
        let mut week = params.start_scoring_period;
        loop {
            let client = self.clone();
            let sem = Arc::clone(&sem);
            let week_params = params.clone();
            set.spawn(async move {
                let _permit = sem.acquire_owned().await.map_err(|_| Error::Request)?;
                let raw = one_body(client.transactions_body(week_params, week).await?)?;
                let txns =
                    map_blocking(move || wire::transaction::transactions_from_payload(raw)).await?;
                Ok::<_, Error>((week, txns))
            });
            if week == params.end_scoring_period {
                break;
            }
            week = week.checked_add(1).ok_or(Error::InvalidWeekRange)?;
        }
        let mut pairs = Vec::new();
        while let Some(joined) = set.join_next().await {
            pairs.push(joined.map_err(|_| Error::Request)??);
        }
        pairs.sort_unstable_by_key(|(w, _)| *w);
        Ok(pairs.into_iter().flat_map(|(_, t)| t).collect())
    }

    pub async fn player_card(&self, params: PlayerCardParams) -> Result<PlayerCard, Error> {
        let raw = one_body(self.player_card_body(params).await?)?;
        map_blocking(move || wire::player::player_card_from_payload(raw)).await
    }

    pub async fn recent_activity(
        &self,
        params: ActivityParams,
    ) -> Result<Vec<ActivityTopic>, Error> {
        let raw = one_body(self.activity_body(params).await?)?;
        map_blocking(move || wire::activity::activity_from_body(raw)).await
    }

    pub async fn message_board(
        &self,
        params: MessageBoardParams,
    ) -> Result<Vec<MessageTopic>, Error> {
        let raw = one_body(self.message_board_body(params).await?)?;
        map_blocking(move || wire::activity::message_topics_from_payload(raw)).await
    }

    /// Kona `appliedTotal` for rostered and available QB, RB, WR, TE, D/ST, K.
    pub async fn projections(&self, params: ProjectionsParams) -> Result<Vec<Projection>, Error> {
        let players = self.kona_pages(&params, projections_filter()).await?;
        Ok(wire::player::projections(
            players,
            params.season,
            params.scoring_period,
        ))
    }

    pub(crate) async fn season_get(&self, season: u16) -> Result<Fetched, Error> {
        let path = fill_path(urls::SEASON, season, 0);
        let mut url = self.http.fantasy_url(&path)?;
        url.query_pairs_mut()
            .append_pair(urls::QUERY_VIEW, urls::VIEW_PRO_TEAM_SCHEDULES);
        let got = self.http.get(url, self.cookies.as_ref(), None).await?;
        Ok(Fetched {
            bytes: got.bytes,
            player_count: got.player_count,
            history: false,
        })
    }

    async fn kona_pages(
        &self,
        params: &PlayersParams,
        filter: Value,
    ) -> Result<Vec<Player>, Error> {
        let mut out = Vec::new();
        let mut offset: u32 = paging::KONA_EMPTY_OFFSET;
        let mut pages: u32 = 0;
        let mut total: Option<u32> = None;
        let mut wanted = params.filter.limit.unwrap_or(u32::MAX);
        loop {
            let limit = wanted.min(self.page_limit);
            let (body, player_count) = self
                .kona_page_body(params, filter.clone(), limit, offset)
                .await?;
            if let Some(n) = player_count {
                total = Some(n);
            }
            let body = one_body(body)?;
            let sent = body.players.as_ref().map_or(0, Vec::len);
            let n = u32::try_from(sent).unwrap_or(u32::MAX);
            let page = map_blocking(move || wire::player::kona_players_from_payload(body)).await?;
            pages += 1;
            out.extend(page);
            offset = offset
                .checked_add(n)
                .ok_or_else(|| Error::decode("kona offset overflow"))?;
            wanted = wanted.saturating_sub(n);
            if n < limit || wanted == 0 || total.is_some_and(|t| offset >= t) {
                break;
            }
            if pages >= self.max_pages {
                let fetched = u32::try_from(out.len()).unwrap_or(u32::MAX);
                return Err(Error::PageCap {
                    pages,
                    fetched,
                    total,
                });
            }
        }
        Ok(out)
    }

    async fn players_by_ids(
        &self,
        season: u16,
        ids: &[i64],
    ) -> Result<HashMap<i64, Player>, Error> {
        let mut map = HashMap::new();
        if ids.is_empty() {
            return Ok(map);
        }
        for (pages, chunk) in ids.chunks(self.page_limit as usize).enumerate() {
            let pages = u32::try_from(pages).unwrap_or(u32::MAX);
            if pages >= self.max_pages {
                return Err(Error::PageCap {
                    pages,
                    fetched: u32::try_from(map.len()).unwrap_or(u32::MAX),
                    total: None,
                });
            }
            let raw = one_body(self.kona_ids_body(season, chunk).await?)?;
            for p in map_blocking(move || wire::player::kona_players_from_payload(raw)).await? {
                map.insert(p.id, p);
            }
        }
        Ok(map)
    }
}
