use std::collections::BTreeMap;

use serde::Serialize;
use smallvec::SmallVec;
use smol_str::SmolStr;

use crate::generated::paging;
use crate::nfl_team::NflTeam;
use crate::position::{LineupSlot, Position};
use crate::ser;
use crate::stats::{receptions, Stat};

pub use crate::generated::{InjuryStatus, PlayerStatus};

/// A player. `position` comes from `defaultPositionId`, not `lineupSlotId`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Player {
    pub id: i64,
    pub first_name: SmolStr,
    pub last_name: SmolStr,
    pub full_name: SmolStr,
    /// `None` when `defaultPositionId` is absent. Not `Unknown(-1)`.
    #[serde(serialize_with = "ser::shown_opt")]
    pub position: Option<Position>,
    /// `proTeamId` 0 (FA) is [`None`].
    #[serde(serialize_with = "ser::shown_opt")]
    pub nfl_team: Option<NflTeam>,
    #[serde(serialize_with = "ser::shown_list")]
    pub eligible_slots: SmallVec<[LineupSlot; 8]>,
    #[serde(serialize_with = "ser::shown_opt")]
    pub injury_status: Option<InjuryStatus>,
    pub injured: Option<bool>,
    pub percent_owned: Option<f64>,
    pub percent_started: Option<f64>,
    #[serde(serialize_with = "ser::shown_opt")]
    pub status: Option<PlayerStatus>,
    pub on_team_id: Option<u32>,
    pub stats: Vec<PlayerStatLine>,
    #[serde(skip)]
    pub raw: crate::payload::Player,
}

impl Player {
    /// The weekly line for this season and scoring period, `statSplitTypeId == 1`,
    /// projected or not. `line.season` must equal `season`; a `seasonId` 0
    /// wildcard is not this line. Season totals (`scoringPeriodId` 0,
    /// `statSplitTypeId` 0) are not this line.
    pub fn stat_line(
        &self,
        season: u16,
        scoring_period: u16,
        projected: bool,
    ) -> Option<&PlayerStatLine> {
        self.stats.iter().find(|line| {
            line.season == Some(season)
                && line.scoring_period == Some(scoring_period)
                && line.split_type == Some(paging::STAT_SPLIT_WEEKLY)
                && line.projected == projected
        })
    }

    /// Receptions from the weekly actual line, preferring ESPN id 53 over 41.
    /// Does not sum 53 and 41. Does not fall back to the season line.
    pub fn receptions(&self, season: u16, scoring_period: u16) -> Option<f64> {
        self.stat_line(season, scoring_period, false)
            .and_then(|line| receptions(&line.stats))
    }
}

/// One ESPN `player.stats[]` row. Scores are `f64`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlayerStatLine {
    pub season: Option<u16>,
    pub scoring_period: Option<u16>,
    pub projected: bool,
    pub split_type: Option<i64>,
    pub applied_total: Option<f64>,
    pub applied_stats: BTreeMap<i64, f64>,
    pub stats: BTreeMap<i64, f64>,
}

impl PlayerStatLine {
    pub fn stat(&self, stat: Stat) -> Option<f64> {
        if stat == Stat::Receptions {
            receptions(&self.stats)
        } else {
            self.stats.get(&stat.espn_id()).copied()
        }
    }
}

/// `kona_playercard` for one player.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PlayerCard {
    pub player: Player,
    pub applied_stat_total: Option<f64>,
}

/// Kona `appliedTotal` for a scoring period.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Projection {
    pub player: Player,
    pub scoring_period: u16,
    pub applied_total: Option<f64>,
}
