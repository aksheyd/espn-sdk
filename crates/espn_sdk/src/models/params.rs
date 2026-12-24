use serde::Serialize;
use time::{Date, Duration, Month};

use crate::error::Error;
use crate::generated::paging;
use crate::generated::transactions::DEFAULT_TYPES;
use crate::models::player_filter::PlayerFilter;
use crate::models::transaction::TransactionType;

/// Inclusive scoring-period span a transactions call may cover.
pub use crate::generated::paging::MAX_TRANSACTION_WEEKS;

/// Season-scoped read. Used as [`LeagueParams`], [`TeamsParams`], and the
/// other season-only aliases.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Season {
    pub season: u16,
}

impl Season {
    pub fn new(season: u16) -> Self {
        Self { season }
    }
}

/// Season and scoring period. Used as [`RosterParams`], [`ScoreboardParams`],
/// and the other week aliases, and returned by
/// [`Client::current_week`](crate::Client::current_week).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct SeasonWeek {
    pub season: u16,
    pub scoring_period: u16,
}

impl SeasonWeek {
    pub fn new(season: u16, scoring_period: u16) -> Self {
        Self {
            season,
            scoring_period,
        }
    }
}

pub type LeagueParams = Season;
pub type TeamsParams = Season;
pub type DraftParams = Season;
pub type ProTeamsParams = Season;
pub type ProScheduleParams = Season;
pub type MessageBoardParams = Season;
pub type SeasonParams = Season;

pub type StandingsParams = Season;
pub type GameStateParams = Season;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MatchupParams {
    pub season: u16,
    pub matchup_period: u16,
}

impl MatchupParams {
    pub fn new(season: u16, matchup_period: u16) -> Self {
        Self {
            season,
            matchup_period,
        }
    }
}

pub type RosterParams = SeasonWeek;
pub type ScoreboardParams = SeasonWeek;
pub type BoxscoreParams = SeasonWeek;
pub type FreeAgentsParams = PlayersParams;
pub type ProjectionsParams = PlayersParams;

/// Season, scoring period, and an optional [`PlayerFilter`]. Without a filter
/// a read returns every player ESPN lists, most owned first.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlayersParams {
    pub season: u16,
    pub scoring_period: u16,
    pub filter: PlayerFilter,
}

impl PlayersParams {
    pub fn new(season: u16, scoring_period: u16) -> Self {
        Self {
            season,
            scoring_period,
            filter: PlayerFilter::default(),
        }
    }

    pub fn filter(mut self, filter: PlayerFilter) -> Self {
        self.filter = filter;
        self
    }
}

/// Inclusive YYYYMMDD window for the NFL scoreboard. Validated before HTTP.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NflScoreboardParams {
    pub(crate) start: u32,
    pub(crate) end: u32,
}

impl NflScoreboardParams {
    /// `start` and `end` are `YYYYMMDD`. `start` must be on or before `end`.
    pub fn new(start: u32, end: u32) -> Result<Self, Error> {
        let start_date = parse_yyyymmdd(start)?;
        let end_date = parse_yyyymmdd(end)?;
        if start_date > end_date {
            return Err(Error::InvalidDateWindow);
        }
        Ok(Self { start, end })
    }

    pub fn start(self) -> u32 {
        self.start
    }

    pub fn end(self) -> u32 {
        self.end
    }

    pub fn start_date(self) -> Result<Date, Error> {
        parse_yyyymmdd(self.start)
    }

    pub fn end_date(self) -> Result<Date, Error> {
        parse_yyyymmdd(self.end)
    }

    /// This window as two halves, or [`None`] for a single day.
    pub(crate) fn halves(self) -> Result<Option<(Self, Self)>, Error> {
        let start = self.start_date()?;
        let end = self.end_date()?;
        let middle = start.saturating_add((end - start) / 2);
        Ok(middle.next_day().filter(|next| *next <= end).map(|next| {
            let first = Self {
                start: self.start,
                end: yyyymmdd(middle),
            };
            let second = Self {
                start: yyyymmdd(next),
                end: self.end,
            };
            (first, second)
        }))
    }

    /// This window cut into parts short enough for ESPN to return in full.
    pub(crate) fn windows(self) -> Result<Vec<Self>, Error> {
        let mut start = self.start_date()?;
        let end = self.end_date()?;
        let days = (end - start).whole_days() + 1;
        if !(1..=i64::from(paging::MAX_NFL_WINDOW_DAYS)).contains(&days) {
            return Err(Error::InvalidDateWindow);
        }
        let step = Duration::days(i64::from(paging::NFL_WINDOW_DAYS) - 1);
        let mut out = Vec::new();
        loop {
            let last = start.saturating_add(step).min(end);
            out.push(Self {
                start: yyyymmdd(start),
                end: yyyymmdd(last),
            });
            match last.next_day() {
                Some(next) if next <= end => start = next,
                _ => return Ok(out),
            }
        }
    }
}

fn yyyymmdd(date: Date) -> u32 {
    date.year().unsigned_abs() * 10_000
        + u32::from(u8::from(date.month())) * 100
        + u32::from(date.day())
}

pub(crate) fn parse_yyyymmdd(n: u32) -> Result<Date, Error> {
    if !(paging::YYYYMMDD_MIN..=paging::YYYYMMDD_MAX).contains(&n) {
        return Err(Error::InvalidDateWindow);
    }
    let year = (n / 10_000) as i32;
    let month = (n / 100) % 100;
    let day = n % 100;
    let month = u8::try_from(month)
        .ok()
        .and_then(|m| Month::try_from(m).ok())
        .ok_or(Error::InvalidDateWindow)?;
    let day = u8::try_from(day).map_err(|_| Error::InvalidDateWindow)?;
    Date::from_calendar_date(year, month, day).map_err(|_| Error::InvalidDateWindow)
}

/// Transactions for an inclusive scoring-period range.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransactionsParams {
    pub season: u16,
    pub start_scoring_period: u16,
    pub end_scoring_period: u16,
    pub types: Vec<TransactionType>,
}

impl TransactionsParams {
    /// Defaults the type filter to FREEAGENT, WAIVER, WAIVER_ERROR, TRADE_ACCEPT.
    pub fn new(season: u16, start_scoring_period: u16, end_scoring_period: u16) -> Self {
        Self {
            season,
            start_scoring_period,
            end_scoring_period,
            types: DEFAULT_TYPES.to_vec(),
        }
    }

    pub fn types(mut self, types: impl Into<Vec<TransactionType>>) -> Self {
        self.types = types.into();
        self
    }

    /// Set the type filter from ESPN names, such as `WAIVER`.
    pub fn type_names<S: AsRef<str>>(self, names: &[S]) -> Result<Self, Error> {
        let types: Vec<TransactionType> = names
            .iter()
            .map(|name| match TransactionType::from_espn(name.as_ref()) {
                TransactionType::Unknown => Err(Error::InvalidTransactionType),
                known => Ok(known),
            })
            .collect::<Result<_, _>>()?;
        Ok(self.types(types))
    }

    /// Inclusive week count. `None` if start is after end.
    pub fn week_count(&self) -> Option<u16> {
        self.end_scoring_period
            .checked_sub(self.start_scoring_period)
            .and_then(|n| n.checked_add(1))
    }
}

/// One player's card.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlayerCardParams {
    pub season: u16,
    pub player_id: i64,
    pub scoring_period: u16,
}

impl PlayerCardParams {
    pub fn new(season: u16, player_id: i64, scoring_period: u16) -> Self {
        Self {
            season,
            player_id,
            scoring_period,
        }
    }
}

/// Recent transaction activity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActivityParams {
    pub season: u16,
    pub limit: u32,
}

impl ActivityParams {
    pub fn new(season: u16) -> Self {
        Self {
            season,
            limit: paging::ACTIVITY_DEFAULT_LIMIT,
        }
    }

    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = limit;
        self
    }
}
