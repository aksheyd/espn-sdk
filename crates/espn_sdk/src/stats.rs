//! ESPN scoring stat ids, from `data/stats.yaml`.

use std::collections::BTreeMap;

use crate::generated::paging;
pub use crate::generated::Stat;

/// Receptions from a raw ESPN `stats` map: preferred id if present, else legacy.
/// The two are never added.
pub fn receptions(stats: &BTreeMap<i64, f64>) -> Option<f64> {
    stats
        .get(&paging::RECEPTIONS_PREFERRED_STAT_ID)
        .copied()
        .or_else(|| stats.get(&paging::RECEPTIONS_LEGACY_STAT_ID).copied())
}
