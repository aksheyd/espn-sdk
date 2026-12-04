use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use smallvec::SmallVec;
use smol_str::SmolStr;

use crate::de::{self, Extras};
use crate::generated::paging;
use crate::generated::{InjuryStatus, LineupSlot, NflTeam, Position, Stat};
use crate::stats::receptions;

pub use crate::generated::PlayerStatus;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct KonaBody {
    #[serde(default)]
    pub players: Option<Vec<KonaPlayer>>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

/// `players_wl` is a top-level array.
pub type PlayersWl = Vec<Player>;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub id: Option<i64>,
    #[serde(default, deserialize_with = "de::smol_or_empty")]
    pub first_name: SmolStr,
    #[serde(default, deserialize_with = "de::smol_or_empty")]
    pub last_name: SmolStr,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub full_name: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub default_position_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub pro_team_id: Option<i64>,
    #[serde(default)]
    pub eligible_slots: Vec<i64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub injury_status: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub injured: Option<bool>,
    #[serde(default)]
    pub ownership: Option<Ownership>,
    #[serde(default)]
    pub stats: Vec<PlayerStatLine>,
    /// Present on kona entries, not on the nested `player` object.
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub status: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub on_team_id: Option<u32>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl Player {
    pub fn display_name(&self) -> SmolStr {
        if let Some(n) = &self.full_name {
            if !n.is_empty() {
                return n.clone();
            }
        }
        let mut n = String::from(self.first_name.as_str());
        if !self.last_name.is_empty() {
            if !n.is_empty() {
                n.push(' ');
            }
            n.push_str(self.last_name.as_str());
        }
        SmolStr::new(n)
    }

    pub fn position(&self) -> Option<Position> {
        self.default_position_id.map(Position::from_espn)
    }

    pub fn nfl_team(&self) -> Option<NflTeam> {
        self.pro_team_id.and_then(NflTeam::from_espn)
    }

    pub fn slots(&self) -> SmallVec<[LineupSlot; 8]> {
        self.eligible_slots
            .iter()
            .map(|id| LineupSlot::from_espn(*id))
            .collect()
    }

    pub fn injury(&self) -> Option<InjuryStatus> {
        self.injury_status.as_deref().map(InjuryStatus::from_espn)
    }

    pub fn roster_status(&self) -> Option<PlayerStatus> {
        self.status.as_deref().map(PlayerStatus::from_espn)
    }

    pub fn team_id(&self) -> Option<u32> {
        match self.on_team_id {
            Some(0) | None => None,
            Some(id) => Some(id),
        }
    }

    pub fn percent_owned(&self) -> Option<f64> {
        self.ownership.as_ref().and_then(|o| o.percent_owned)
    }

    pub fn percent_started(&self) -> Option<f64> {
        self.ownership.as_ref().and_then(|o| o.percent_started)
    }

    /// Weekly line for this season and scoring period, `statSplitTypeId` weekly.
    /// Season totals (`scoringPeriodId` 0, split 0) are not this line.
    pub fn stat_line(
        &self,
        season: u16,
        scoring_period: u16,
        projected: bool,
    ) -> Option<&PlayerStatLine> {
        let want_source = if projected {
            paging::STAT_SOURCE_PROJECTED
        } else {
            paging::STAT_SOURCE_ACTUAL
        };
        self.stats.iter().find(|line| {
            line.season_id == Some(season)
                && line.scoring_period_id == Some(scoring_period)
                && line.stat_split_type_id == Some(paging::STAT_SPLIT_WEEKLY)
                && line.stat_source_id == Some(want_source)
        })
    }

    pub fn receptions(&self, season: u16, scoring_period: u16) -> Option<f64> {
        self.stat_line(season, scoring_period, false)
            .and_then(|line| receptions(&line.f64_stats()))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ownership {
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub percent_owned: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub percent_started: Option<f64>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerStatLine {
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub season_id: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub scoring_period_id: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub stat_source_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub stat_split_type_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub applied_total: Option<f64>,
    #[serde(default, deserialize_with = "de::i64_map")]
    pub applied_stats: BTreeMap<i64, serde_json::Value>,
    #[serde(default, deserialize_with = "de::i64_map")]
    pub stats: BTreeMap<i64, serde_json::Value>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl PlayerStatLine {
    pub fn projected(&self) -> bool {
        self.stat_source_id == Some(paging::STAT_SOURCE_PROJECTED)
    }

    pub fn f64_stats(&self) -> BTreeMap<i64, f64> {
        f64_map(&self.stats)
    }

    pub fn f64_applied(&self) -> BTreeMap<i64, f64> {
        f64_map(&self.applied_stats)
    }

    pub fn stat(&self, stat: Stat) -> Option<f64> {
        let stats = self.f64_stats();
        if stat == Stat::Receptions {
            receptions(&stats)
        } else {
            stats.get(&stat.espn_id()).copied()
        }
    }
}

fn f64_map(raw: &BTreeMap<i64, serde_json::Value>) -> BTreeMap<i64, f64> {
    raw.iter()
        .filter_map(|(k, v)| de::value_f64(v).ok().map(|n| (*k, n)))
        .collect()
}

/// A kona `players[]` row: identity on the entry, details under `player`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KonaPlayer {
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub status: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub on_team_id: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub applied_stat_total: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub draft_auction_value: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub dropped_by_eliminated_team: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub keeper_value: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub keeper_value_future: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub lineup_locked: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub roster_locked: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub trade_locked: Option<bool>,
    #[serde(default)]
    pub player: Option<Player>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl KonaPlayer {
    pub fn into_player(self) -> Player {
        let mut player = self.player.unwrap_or_default();
        if let Some(id) = self.id {
            player.id = Some(id);
        }
        if player.status.is_none() {
            player.status = self.status;
        }
        if player.on_team_id.is_none() {
            player.on_team_id = self.on_team_id;
        }
        player
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerCard {
    pub player: Player,
    pub applied_stat_total: Option<f64>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Projection {
    pub player: Player,
    pub scoring_period: u16,
    pub applied_total: f64,
}
