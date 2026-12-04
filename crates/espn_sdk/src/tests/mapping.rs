use std::collections::BTreeMap;

use crate::nfl_team::NflTeam;
use crate::position::{LineupSlot, Position};
use crate::stats::{receptions, Stat};
use crate::wire;

#[test]
fn default_position_ids_2025() {
    assert_eq!(Position::from_espn(1), Position::Qb);
    assert_eq!(Position::from_espn(2), Position::Rb);
    assert_eq!(Position::from_espn(3), Position::Wr);
    assert_eq!(Position::from_espn(4), Position::Te);
    assert_eq!(Position::from_espn(5), Position::K);
    assert_eq!(Position::from_espn(7), Position::P);
    assert_eq!(Position::from_espn(9), Position::Dt);
    assert_eq!(Position::from_espn(10), Position::De);
    assert_eq!(Position::from_espn(11), Position::Lb);
    assert_eq!(Position::from_espn(12), Position::Cb);
    assert_eq!(Position::from_espn(13), Position::S);
    assert_eq!(Position::from_espn(14), Position::Hc);
    assert_eq!(Position::from_espn(15), Position::Tqb);
    assert_eq!(Position::from_espn(16), Position::Dst);
    assert_eq!(Position::from_espn(99), Position::Unknown(99));
}

#[test]
fn flex_slots_and_bench_and_unknown() {
    for id in [3, 5, 7, 11, 14, 15, 23] {
        assert!(
            LineupSlot::from_espn(id).is_flex(),
            "slot {id} should be flex"
        );
    }
    assert!(!LineupSlot::from_espn(16).is_flex(), "D/ST is not flex");
    assert_eq!(LineupSlot::from_espn(20), LineupSlot::Bench);
    assert_eq!(LineupSlot::from_espn(77), LineupSlot::Unknown(77));
}

#[test]
fn pro_team_zero_is_fa_and_28_is_wsh() {
    assert_eq!(NflTeam::from_espn(0), None);
    assert_eq!(NflTeam::from_espn(28), Some(NflTeam::Wsh));
    assert_eq!(NflTeam::Wsh.to_string(), "WSH");
}

#[test]
fn receptions_prefer_53_not_sum() {
    let mut stats = BTreeMap::new();
    stats.insert(41, 2.0);
    stats.insert(53, 5.0);
    assert_eq!(receptions(&stats), Some(5.0));
    stats.remove(&53);
    assert_eq!(receptions(&stats), Some(2.0));
    assert_eq!(Stat::from_espn(45), Stat::RecTd40p);
    assert_eq!(Stat::from_espn(46), Stat::RecTd50p);
    assert_eq!(Stat::from_espn(56), Stat::Rec100YdGame);
    assert_eq!(Stat::from_espn(57), Stat::Rec200YdGame);
    assert_eq!(Stat::from_espn(103), Stat::IntReturnTd);
    assert_eq!(Stat::from_espn(104), Stat::FumbleReturnTd);
}

#[test]
fn kona_uses_players_key() {
    let body: serde_json::Value =
        serde_json::from_str(&crate::tests::fixture("kona_players.json")).unwrap();
    assert!(body.get("players").is_some());
    let raw: crate::payload::KonaBody = serde_json::from_value(body).unwrap();
    let players = wire::player::kona_players_from_payload(raw).unwrap();
    let fa = players.iter().find(|p| p.id == 999001).unwrap();
    assert_eq!(fa.nfl_team, None, "proTeamId 0 is FA");
    assert_eq!(fa.receptions(2025, 1), Some(5.0));
    assert_eq!(fa.position, Some(Position::Wr));

    let mcmillan = players.iter().find(|p| p.id == 4685472).unwrap();
    assert_eq!(
        mcmillan.receptions(2025, 1),
        None,
        "week-1 actual has no 53/41; must not use season 41=70"
    );
    let season_line = mcmillan
        .stats
        .iter()
        .find(|l| l.scoring_period == Some(0) && l.split_type == Some(0) && !l.projected)
        .unwrap();
    assert_eq!(crate::stats::receptions(&season_line.stats), Some(70.0));

    let smith = players.iter().find(|p| p.id == 4241478).unwrap();
    assert_eq!(
        smith.receptions(2025, 1),
        Some(3.0),
        "week-1 prefers 53, not season 77"
    );
}

#[test]
fn players_wl_is_a_top_level_array() {
    let body: serde_json::Value =
        serde_json::from_str(&crate::tests::fixture("players_wl.json")).unwrap();
    assert!(body.is_array());
    let raw: crate::payload::PlayersWl = serde_json::from_value(body).unwrap();
    let players: Vec<_> = raw
        .into_iter()
        .filter_map(|p| wire::player::player_from_payload(p).ok())
        .collect();
    assert_eq!(players.len(), 8);
    assert!(players.iter().any(|p| p.nfl_team.is_none()));
}

#[test]
fn history_first_takes_index_zero() {
    let body: serde_json::Value =
        serde_json::from_str(&crate::tests::fixture("history_2017.json")).unwrap();
    let items = body.as_array().unwrap();
    assert_eq!(items[0]["seasonId"], 2017);
}
