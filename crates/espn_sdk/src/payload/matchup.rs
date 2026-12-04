use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::de::{self, Extras};
use crate::generated::paging;
use crate::generated::{LineupSlot, Winner};
use crate::payload::player::Player;
use crate::payload::team::Roster;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Matchup {
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub matchup_period_id: Option<u16>,
    #[serde(default)]
    pub home: Option<MatchupSide>,
    #[serde(default)]
    pub away: Option<MatchupSide>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub winner: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub playoff_tier_type: Option<SmolStr>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl Matchup {
    pub fn winner_enum(&self) -> Option<Winner> {
        self.winner.as_deref().and_then(Winner::from_espn)
    }

    pub fn playoff_tier(&self) -> Option<SmolStr> {
        self.playoff_tier_type
            .as_ref()
            .filter(|s| s.as_str() != paging::PLAYOFF_TIER_NONE)
            .cloned()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchupSide {
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub team_id: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub total_points: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub total_points_live: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub total_projected_points_live: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub adjustment: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub tiebreak: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub elimination_matchup_period: Option<u16>,
    #[serde(default, deserialize_with = "de::i64_map")]
    pub points_by_scoring_period: BTreeMap<i64, serde_json::Value>,
    #[serde(default)]
    pub cumulative_score: Option<CumulativeScore>,
    #[serde(default)]
    pub roster_for_current_scoring_period: Option<Roster>,
    #[serde(default)]
    pub roster_for_matchup_period: Option<Roster>,
    #[serde(default)]
    pub roster_for_matchup_period_delayed: Option<Roster>,
    #[serde(default)]
    pub cumulative_score_live: Option<CumulativeScore>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub total_projected_points: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub win_probability: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub games_played: Option<u32>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl MatchupSide {
    pub fn live(&self) -> bool {
        self.total_points_live.is_some()
    }

    /// Live (`totalPointsLive`, including `0`) only on a one-week row.
    /// A listed weekly slice wins on a multi-week or off-period row.
    /// Then live, then this week's period map, then `totalPoints`.
    /// A non-numeric live value or this week's listed value is Decode.
    /// Sibling weeks are not parsed.
    pub fn points_for(
        &self,
        matchup_period: u16,
        scoring_period: u16,
    ) -> Result<Option<f64>, crate::Error> {
        let this_week = self.period_points(scoring_period)?;
        let multi_week = matchup_period != scoring_period
            || self
                .points_by_scoring_period
                .keys()
                .any(|k| *k != i64::from(scoring_period));
        if multi_week {
            if let Some(points) = this_week {
                return Ok(Some(points));
            }
        }
        if let Some(points) = self.total_points_live {
            return Ok(Some(points));
        }
        if let Some(points) = this_week {
            return Ok(Some(points));
        }
        Ok(self.total_points)
    }

    fn period_points(&self, scoring_period: u16) -> Result<Option<f64>, crate::Error> {
        match self
            .points_by_scoring_period
            .get(&i64::from(scoring_period))
        {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(v) => de::value_f64(v)
                .map(Some)
                .map_err(|e| crate::Error::decode(format!("pointsByScoringPeriod: {e}"))),
        }
    }

    pub fn covers(&self, scoring_period: u16) -> bool {
        self.points_by_scoring_period
            .contains_key(&i64::from(scoring_period))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CumulativeScore {
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub wins: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub losses: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub ties: Option<u32>,
    #[serde(default)]
    pub score_by_stat: Option<BTreeMap<SmolStr, StatScore>>,
    #[serde(default)]
    pub stat_by_slot: Option<serde_json::Value>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatScore {
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub ineligible: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub rank: Option<f64>,
    #[serde(default)]
    pub result: Option<serde_json::Value>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub score: Option<f64>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

pub type Boxscore = Matchup;

#[derive(Clone, Debug, PartialEq)]
pub struct BoxscoreSide {
    pub team_id: Option<u32>,
    pub points: Option<f64>,
    pub live: bool,
    pub projected_points: Option<f64>,
    pub players: Vec<BoxscorePlayer>,
}

impl BoxscoreSide {
    pub fn from_side(
        side: &MatchupSide,
        matchup_period: u16,
        season: u16,
        scoring_period: u16,
    ) -> Result<Self, crate::Error> {
        let roster = side
            .roster_for_current_scoring_period
            .as_ref()
            .or(side.roster_for_matchup_period.as_ref());
        let mut players = Vec::new();
        if let Some(r) = roster {
            for e in &r.entries {
                let player = e.player();
                let points = e
                    .player_pool_entry
                    .as_ref()
                    .and_then(|p| p.applied_stat_total)
                    .or_else(|| {
                        player
                            .stat_line(season, scoring_period, false)
                            .and_then(|l| l.applied_total)
                    });
                let projected_points = player
                    .stat_line(season, scoring_period, true)
                    .and_then(|l| l.applied_total);
                players.push(BoxscorePlayer {
                    player,
                    lineup_slot: e.lineup_slot(),
                    points,
                    projected_points,
                });
            }
        }
        Ok(Self {
            team_id: side.team_id,
            points: side.points_for(matchup_period, scoring_period)?,
            live: side.live(),
            projected_points: side.total_projected_points_live,
            players,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoxscorePlayer {
    pub player: Player,
    pub lineup_slot: Option<LineupSlot>,
    pub points: Option<f64>,
    pub projected_points: Option<f64>,
}

/// Whether a matchup row applies to `scoring_period`.
pub fn covers_scoring_period(m: &Matchup, scoring_period: u16) -> bool {
    if m.matchup_period_id == Some(scoring_period) {
        return true;
    }
    for side in [&m.home, &m.away].into_iter().flatten() {
        if side.covers(scoring_period)
            || side.roster_for_current_scoring_period.is_some()
            || side.roster_for_matchup_period.is_some()
        {
            return true;
        }
    }
    false
}

pub fn side_points(
    side: Option<&MatchupSide>,
    matchup_period: u16,
    scoring_period: u16,
) -> Result<Option<f64>, crate::Error> {
    match side {
        Some(s) => s.points_for(matchup_period, scoring_period),
        None => Ok(None),
    }
}
