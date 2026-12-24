//! ESPN scoring stat ids, from `data/stats.yaml`.

use std::borrow::Cow;
use std::collections::BTreeMap;

use strum::IntoEnumIterator;

use crate::generated::paging;
pub use crate::generated::Stat;

/// The name of every ESPN stat id. Both receptions ids are `rec`.
pub fn stat_names() -> BTreeMap<i64, Cow<'static, str>> {
    Stat::iter()
        .filter(|stat| !matches!(stat, Stat::Unknown(_)))
        .map(|stat| (stat.espn_id(), stat.as_cow()))
        .chain([(paging::RECEPTIONS_LEGACY_STAT_ID, Stat::Receptions.as_cow())])
        .collect()
}

/// Receptions from a raw ESPN `stats` map: preferred id if present, else legacy.
/// The two are never added.
pub fn receptions(stats: &BTreeMap<i64, f64>) -> Option<f64> {
    stats
        .get(&paging::RECEPTIONS_PREFERRED_STAT_ID)
        .copied()
        .or_else(|| stats.get(&paging::RECEPTIONS_LEGACY_STAT_ID).copied())
}
