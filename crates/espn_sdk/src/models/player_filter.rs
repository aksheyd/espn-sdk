use std::borrow::Cow;

use serde_json::{json, Map, Value};
use strum::IntoEnumIterator;

use crate::client::obj;
use crate::error::Error;
pub use crate::generated::PlayerSort;
use crate::generated::{paging, urls};
use crate::generated::{LineupSlot, NflTeam};

/// Which players to read. Every part is optional, and ESPN applies all of
/// them, so a filtered read is also a smaller download.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PlayerFilter {
    pub(crate) positions: Vec<LineupSlot>,
    pub(crate) nfl_teams: Vec<NflTeam>,
    pub(crate) ids: Vec<i64>,
    pub(crate) name: Option<String>,
    pub(crate) sort: Option<PlayerSort>,
    pub(crate) limit: Option<u32>,
}

impl PlayerFilter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Players who can fill any of these lineup slots. [`LineupSlot::Flex`]
    /// is every running back, wide receiver, and tight end.
    pub fn positions(mut self, positions: impl Into<Vec<LineupSlot>>) -> Self {
        self.positions = positions.into();
        self
    }

    pub fn nfl_teams(mut self, nfl_teams: impl Into<Vec<NflTeam>>) -> Self {
        self.nfl_teams = nfl_teams.into();
        self
    }

    /// ESPN player ids.
    pub fn ids(mut self, ids: impl Into<Vec<i64>>) -> Self {
        self.ids = ids.into();
        self
    }

    /// Players whose full name contains this text, in any letter case.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Highest first. The default is [`PlayerSort::Owned`].
    pub fn sort(mut self, sort: PlayerSort) -> Self {
        self.sort = Some(sort);
        self
    }

    /// At most this many players. A `*_body` read returns one page of this
    /// size.
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Set the positions from slot names, such as `RB`, `D/ST`, or `FLEX`.
    pub fn position_names<S: AsRef<str>>(self, names: &[S]) -> Result<Self, Error> {
        let positions = named(names, LineupSlot::as_cow)?;
        Ok(self.positions(positions))
    }

    /// Set the NFL teams from abbreviations, such as `KC`.
    pub fn nfl_team_names<S: AsRef<str>>(self, names: &[S]) -> Result<Self, Error> {
        let nfl_teams = named(names, NflTeam::as_cow)?;
        Ok(self.nfl_teams(nfl_teams))
    }

    /// Set the sort from its name, such as `week_projection`.
    pub fn sort_name(self, name: &str) -> Result<Self, Error> {
        let sort = PlayerSort::from_espn(name).ok_or(Error::InvalidPlayerFilter)?;
        Ok(self.sort(sort))
    }

    /// Lay this filter over the read's own ESPN filter fields.
    pub(crate) fn apply(
        &self,
        fields: &mut Map<String, Value>,
        season: u16,
        scoring_period: u16,
    ) -> Result<(), Error> {
        if self.limit == Some(0) {
            return Err(Error::InvalidPlayerFilter);
        }
        let mut only = |key: &str, value: Value| {
            fields.insert(key.to_owned(), obj([(urls::VALUE, value)]));
        };
        if !self.positions.is_empty() {
            let ids: Vec<i64> = self.positions.iter().map(|p| p.espn_id()).collect();
            only(urls::FILTER_SLOT_IDS, json!(ids));
        }
        if !self.nfl_teams.is_empty() {
            let ids: Vec<i64> = self.nfl_teams.iter().map(|t| t.espn_id()).collect();
            only(urls::FILTER_PRO_TEAM_IDS, json!(ids));
        }
        if !self.ids.is_empty() {
            only(urls::FILTER_IDS, json!(self.ids));
        }
        if let Some(name) = &self.name {
            only(urls::FILTER_NAME, json!(name));
        }
        if let Some(sort) = self.sort {
            let (key, value) = match sort {
                PlayerSort::Owned => (urls::SORT_PERC_OWNED, None),
                PlayerSort::Started => (urls::SORT_PERC_STARTED, None),
                PlayerSort::Trending => (urls::SORT_PERC_CHANGED, None),
                PlayerSort::SeasonPoints => (
                    urls::SORT_APPLIED_TOTAL,
                    Some(json!(format!("{}{season}", paging::STAT_ID_SEASON))),
                ),
                PlayerSort::WeekPoints => {
                    (urls::SORT_APPLIED_TOTAL_WEEK, Some(json!(scoring_period)))
                }
                PlayerSort::WeekProjection => (
                    urls::SORT_APPLIED_TOTAL,
                    Some(json!(format!(
                        "{}{season}{scoring_period}",
                        paging::STAT_ID_WEEK_PROJECTION
                    ))),
                ),
            };
            let mut order = crate::client::sort_owned();
            if let (Some(order), Some(value)) = (order.as_object_mut(), value) {
                order.insert(urls::VALUE.to_owned(), value);
            }
            fields.remove(urls::SORT_PERC_OWNED);
            fields.insert(key.to_owned(), order);
        }
        Ok(())
    }
}

fn named<T, S>(names: &[S], text: impl Fn(T) -> Cow<'static, str>) -> Result<Vec<T>, Error>
where
    T: IntoEnumIterator + Copy,
    S: AsRef<str>,
{
    names
        .iter()
        .map(|name| {
            T::iter()
                .find(|item| matches!(text(*item), Cow::Borrowed(t) if t == name.as_ref()))
                .ok_or(Error::InvalidPlayerFilter)
        })
        .collect()
}
