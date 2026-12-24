use std::collections::HashSet;

use crate::client::{map_blocking, Client};
use crate::error::Error;
use crate::fetch::run_bounded;
use crate::models::{NflScoreboard, NflScoreboardParams};
use crate::payload;
use crate::wire;

impl Client {
    /// NFL games in an inclusive YYYYMMDD window of up to 366 days. Validated
    /// before HTTP. Cookies are never sent (`site.api`).
    ///
    /// ESPN returns at most 100 games and times out on a long window, so a
    /// window over 7 days is read in parts and joined. A part that ESPN fails
    /// with a 5xx is read again as two halves, because ESPN can keep repeating
    /// the failure for the same dates.
    pub async fn nfl_scoreboard(
        &self,
        params: NflScoreboardParams,
    ) -> Result<NflScoreboard, Error> {
        let reads = params.windows()?.into_iter().map(|window| {
            let client = self.clone();
            async move { client.nfl_games_part(window).await }
        });
        let mut parts = run_bounded(reads).await?.into_iter().flatten();
        let mut raw = parts
            .next()
            .ok_or_else(|| Error::decode("no scoreboard window"))?;
        raw.events.extend(parts.flat_map(|part| part.events));
        let mut seen = HashSet::new();
        raw.events
            .retain(|event| event.id.is_none() || seen.insert(event.id.clone()));
        map_blocking(move || wire::nfl::scoreboard_from_payload(raw, params.start, params.end))
            .await
    }

    async fn nfl_games_part(
        &self,
        window: NflScoreboardParams,
    ) -> Result<Vec<payload::NflScoreboard>, Error> {
        let mut todo = vec![window];
        let mut out = Vec::new();
        while let Some(window) = todo.pop() {
            match self.nfl_scoreboard_body(window).await {
                Ok(body) => out.push(body),
                Err(error @ Error::Status { status: 500.., .. }) => {
                    let (first, second) = window.halves()?.ok_or(error)?;
                    todo.extend([second, first]);
                }
                Err(error) => return Err(error),
            }
        }
        Ok(out)
    }
}
