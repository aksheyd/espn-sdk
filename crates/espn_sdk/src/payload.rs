//! Complete typed ESPN football-read JSON. Every recorded field has a typed
//! slot. Keys ESPN adds later land in [`Extras`] and do not fail decode.

mod activity;
mod draft;
mod league;
mod matchup;
mod nfl;
mod player;
mod pro;
mod team;
mod transaction;
mod views;

pub use activity::{
    ActivityMessage, ActivityTopic, CommunicationBody, MessageTarget, MessageTopic, Topic,
    UpdateInfo,
};
pub use draft::{Draft, DraftDetail, DraftPick, DraftSettings};
pub use league::{
    AcquisitionSettings, Division, FinanceSettings, League, LeagueSettings, LeagueStatus,
    MatchupPeriod, RosterSettings, RosterSlotCount, ScheduleSettings, ScoringItem, ScoringSettings,
    TradeSettings,
};
pub use matchup::{
    covers_scoring_period, side_points, Boxscore, BoxscorePlayer, BoxscoreSide, CumulativeScore,
    Matchup, MatchupSide, StatScore,
};
pub use nfl::{
    NflCompetitor, NflEvent, NflFantasySource, NflFullStatus, NflOdds, NflScoreboard,
    NflStatusType, NflVenue,
};
pub use player::{
    KonaBody, KonaPlayer, Ownership, Player, PlayerCard, PlayerStatLine, PlayersWl, Projection,
};
pub use pro::{ProGame, ProSchedule, ProTeam, SeasonBody};
pub use team::{Member, Record, RecordSplit, Roster, RosterEntry, Team, TeamRoster};
pub use transaction::{Transaction, TransactionItem, TransactionsBody};
pub use views::{
    Game, GameSeason, GameSettings, GameState, OpponentRating, PositionAgainstOpponent,
    PositionalRating, ScoringPeriodRef, SimulationResults,
};

pub use crate::de::Extras;
pub use crate::generated::{
    DraftType, InjuryStatus, LineupSlot, NflGameStatus, NflTeam, PlayerStatus, Position, Stat,
    TransactionItemType, TransactionStatus, TransactionType, Winner,
};
