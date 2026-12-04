//! ESPN `proTeamId`. Id 0 is free agent and maps to [`None`].
//! Variants and ids come from `data/nfl_teams.yaml`. Abbreviation for id 28
//! is always `WSH`, even when ESPN sends `Wsh`.

pub use crate::generated::NflTeam;

/// Abbreviation for a named team is [`NflTeam`]'s Display (`WSH`).
/// Unknown teams and FA (`None`) keep the wire string.
pub(crate) fn abbrev_from_wire(team: Option<NflTeam>, wire: Option<&str>) -> smol_str::SmolStr {
    match team {
        Some(NflTeam::Unknown(_)) | None => smol_str::SmolStr::new(wire.unwrap_or("")),
        Some(named) => smol_str::SmolStr::new(&*named.as_cow()),
    }
}
