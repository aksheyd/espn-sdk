//! Unofficial read client for ESPN fantasy football.
//!
//! Football only. No password login. No lineup, waiver, or trade writes.
//! The library never reads the environment. Cookies stay in memory and are
//! never logged or displayed.

#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

mod client;
mod cookies;
mod de;
mod error;
mod fetch;
mod raw;
mod views;
#[allow(dead_code, unused_imports)]
mod generated {
    include!(concat!(env!("OUT_DIR"), "/generated.rs"));
}
mod http;
pub mod models;
pub mod nfl_games;
mod nfl_team;
pub mod payload;
pub mod position;
mod ser;
pub mod stats;
mod wire;

pub use client::Client;
pub use error::{AuthReason, DecodeError, Error};
pub use generated::Scoring;
pub use models::{
    AcquisitionSettings, ActivityAction, ActivityItem, ActivityMessage, ActivityParams,
    ActivityTopic, Boxscore, BoxscoreParams, BoxscorePlayer, BoxscoreSide, Division, Draft,
    DraftParams, DraftPick, DraftType, FreeAgentsParams, GameStateParams, InjuryStatus, League,
    LeagueParams, LeagueStatus, Matchup, MatchupParams, MatchupPeriod, MatchupSide,
    MessageBoardParams, MessageTopic, NflCompetitor, NflGame, NflGameStatus, NflOdds,
    NflScoreboard, NflScoreboardParams, Player, PlayerCard, PlayerCardParams, PlayerFilter,
    PlayerSort, PlayerStatLine, PlayerStatus, PlayersParams, ProGame, ProSchedule,
    ProScheduleParams, ProTeam, ProTeamsParams, Projection, ProjectionsParams, Record, RosterEntry,
    RosterParams, RosterSlotCount, ScheduleSettings, ScoreboardParams, ScoringItem, Season,
    SeasonParams, SeasonWeek, StandingsParams, Team, TeamRoster, TeamsParams, TradeSettings,
    Transaction, TransactionItem, TransactionItemType, TransactionStatus, TransactionType,
    TransactionsParams, Winner, MAX_TRANSACTION_WEEKS,
};
pub use nfl_team::NflTeam;
pub use position::{LineupSlot, Position};
pub use raw::{HistoryBody, LeagueBody};
pub use stats::{receptions, stat_names, Stat};

#[cfg(test)]
mod tests;
