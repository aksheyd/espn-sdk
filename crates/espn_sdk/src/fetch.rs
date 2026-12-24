use std::future::Future;
use std::sync::{Arc, PoisonError};

use reqwest::header::HeaderMap;
use reqwest::Url;
use serde_json::Value;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::client::{fill_path, is_history, Client, Fetched};
use crate::error::Error;
use crate::generated::{paging, urls, Scoring};
use crate::http::{fantasy_filter, GetBody};

/// Run `reads` a few at a time and return their results in order.
pub(crate) async fn run_bounded<T, Fut>(
    reads: impl IntoIterator<Item = Fut>,
) -> Result<Vec<T>, Error>
where
    T: Send + 'static,
    Fut: Future<Output = Result<T, Error>> + Send + 'static,
{
    let sem = Arc::new(Semaphore::new(paging::READ_CONCURRENCY as usize));
    let mut set = JoinSet::new();
    for (i, read) in reads.into_iter().enumerate() {
        let sem = Arc::clone(&sem);
        set.spawn(async move {
            let _permit = sem.acquire_owned().await.map_err(|_| Error::Request)?;
            Ok::<_, Error>((i, read.await?))
        });
    }
    let mut out = Vec::with_capacity(set.len());
    while let Some(joined) = set.join_next().await {
        out.push(joined.map_err(|_| Error::Request)??);
    }
    out.sort_unstable_by_key(|(i, _)| *i);
    Ok(out.into_iter().map(|(_, item)| item).collect())
}

impl Client {
    pub(crate) async fn communication_get(
        &self,
        season: u16,
        view: &str,
        filter: Option<Value>,
    ) -> Result<Fetched, Error> {
        let league_id = self.require_league()?;
        let headers = match filter {
            Some(f) => Some(fantasy_filter(&f)?),
            None => None,
        };
        let primary_history = is_history(season);
        let primary = self.communication_url(season, league_id, view, primary_history)?;
        let alternate = self.communication_url(season, league_id, view, !primary_history)?;
        self.get_with_401_fallback(primary, alternate, headers, primary_history)
            .await
    }

    fn communication_url(
        &self,
        season: u16,
        league_id: u32,
        view: &str,
        history: bool,
    ) -> Result<Url, Error> {
        let template = if history {
            urls::HISTORY_COMMUNICATION
        } else {
            urls::MODERN_COMMUNICATION
        };
        let mut url = self
            .http
            .communication_url(&fill_path(template, season, league_id))?;
        {
            let mut q = url.query_pairs_mut();
            if history {
                q.append_pair(urls::QUERY_SEASON_ID, &season.to_string());
            }
            q.append_pair(urls::QUERY_VIEW, view);
        }
        Ok(url)
    }

    pub(crate) async fn fantasy_get(
        &self,
        season: u16,
        views: &[&str],
        extra: &[(&str, String)],
        headers: Option<HeaderMap>,
    ) -> Result<Fetched, Error> {
        let league_id = self.require_league()?;
        let primary_history = is_history(season);
        let primary = self.league_url(season, league_id, views, extra, primary_history)?;
        let alternate = self.league_url(season, league_id, views, extra, !primary_history)?;
        self.get_with_401_fallback(primary, alternate, headers, primary_history)
            .await
    }

    /// Players from the league, or from ESPN's default league for this scoring
    /// when the client has none.
    pub(crate) async fn players_get(
        &self,
        season: u16,
        view: &str,
        extra: &[(&str, String)],
        headers: HeaderMap,
    ) -> Result<Fetched, Error> {
        if self.league_id.is_some() {
            return self
                .fantasy_get(season, &[view], extra, Some(headers))
                .await;
        }
        let id = match self.scoring {
            Scoring::Standard => paging::DEFAULT_LEAGUE_STANDARD,
            Scoring::Ppr => paging::DEFAULT_LEAGUE_PPR,
        };
        let path = fill_path(urls::DEFAULT_LEAGUE, season, id);
        let url = self.views_url(&path, &[view], extra, None)?;
        let got = self
            .http
            .get(url, self.cookies.as_ref(), Some(headers))
            .await?;
        Ok(Self::fetched(got, false))
    }

    /// One GET. On HTTP 401 only, one GET to the other season URL. The winner
    /// is not stored.
    async fn get_with_401_fallback(
        &self,
        primary: Url,
        alternate: Url,
        headers: Option<HeaderMap>,
        primary_history: bool,
    ) -> Result<Fetched, Error> {
        match self
            .http
            .get(primary, self.cookies.as_ref(), headers.clone())
            .await
        {
            Ok(got) => Ok(Self::fetched(got, primary_history)),
            Err(Error::Unauthorized { .. }) | Err(Error::LeagueNotVisible) => {
                let got = self
                    .http
                    .get(alternate, self.cookies.as_ref(), headers)
                    .await?;
                Ok(Self::fetched(got, !primary_history))
            }
            Err(e) => Err(e),
        }
    }

    fn fetched(got: GetBody, history: bool) -> Fetched {
        Fetched {
            bytes: got.bytes,
            player_count: got.player_count,
            history,
        }
    }

    fn league_url(
        &self,
        season: u16,
        league_id: u32,
        views: &[&str],
        extra: &[(&str, String)],
        history: bool,
    ) -> Result<Url, Error> {
        let template = if history {
            urls::HISTORY_LEAGUE
        } else {
            urls::MODERN_LEAGUE
        };
        let path = fill_path(template, season, league_id);
        self.views_url(&path, views, extra, history.then_some(season))
    }

    fn views_url(
        &self,
        path: &str,
        views: &[&str],
        extra: &[(&str, String)],
        history_season: Option<u16>,
    ) -> Result<Url, Error> {
        let mut url = self.http.fantasy_url(path)?;
        {
            let mut q = url.query_pairs_mut();
            if let Some(season) = history_season {
                q.append_pair(urls::QUERY_SEASON_ID, &season.to_string());
            }
            for view in views {
                q.append_pair(urls::QUERY_VIEW, view);
            }
            for (k, v) in extra {
                q.append_pair(k, v);
            }
        }
        Ok(url)
    }

    pub(crate) async fn parse_value(&self, fetched: Fetched) -> Result<(Value, bool), Error> {
        let sent = self.sent.clone();
        tokio::task::spawn_blocking(move || {
            let value: Value = serde_json::from_slice(&fetched.bytes)
                .map_err(|_| Error::decode("response is not JSON"))?;
            if let Some(sent) = sent {
                *sent.lock().unwrap_or_else(PoisonError::into_inner) = Some(fetched.bytes);
            }
            Ok((value, fetched.history))
        })
        .await
        .map_err(|_| Error::Request)?
    }
}
