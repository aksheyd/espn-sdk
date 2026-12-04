use crate::position::LineupSlot;
use crate::stats::Stat;
use crate::tests::{fixture, mount_league, Servers};
use crate::{LeagueParams, RosterParams, TeamsParams};

#[tokio::test]
async fn league_maps_settings_status_scoring_and_slots() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    mount_league(&servers.fantasy, &fixture("league_settings.json")).await;

    let league = client.league(LeagueParams::new(2025)).await.unwrap();
    assert_eq!(league.id, 123456);
    assert_eq!(league.name.as_str(), "Example League");
    assert_eq!(league.size, 8);
    assert_eq!(league.status.final_scoring_period, 17);
    assert!(!league.scoring_items.is_empty());
    assert!(league
        .scoring_items
        .iter()
        .any(|i| i.stat_id == 103 && i.stat == Stat::IntReturnTd));
    assert!(league
        .scoring_items
        .iter()
        .any(|i| i.stat_id == 104 && i.stat == Stat::FumbleReturnTd));
    assert!(league
        .roster_slots
        .iter()
        .any(|s| s.slot == LineupSlot::Bench && s.count == 7));
    assert!(league
        .roster_slots
        .iter()
        .any(|s| s.slot == LineupSlot::Flex && s.count == 1));
    assert_eq!(league.schedule.matchup_period_count, Some(14));
    assert_eq!(league.playoff_matchup_periods, Some(2));
}

#[tokio::test]
async fn empty_matchup_periods_means_absent_playoff_weeks() {
    let servers = Servers::start().await;
    let client = servers.client(1);
    mount_league(&servers.fantasy, &fixture("league_empty_periods.json")).await;
    let league = client.league(LeagueParams::new(2025)).await.unwrap();
    assert!(league.schedule.matchup_periods.is_empty());
    assert_eq!(league.playoff_matchup_periods, None);
}

#[tokio::test]
async fn playoff_length_zero_without_extra_keys_is_decode() {
    let servers = Servers::start().await;
    let client = servers.client(1);
    mount_league(&servers.fantasy, &fixture("league_playoff_len0.json")).await;
    let err = client.league(LeagueParams::new(2025)).await.unwrap_err();
    assert!(matches!(err, crate::Error::Decode(_)));
}

#[test]
fn playoff_fallback_multiplies_regular_period_length() {
    use std::collections::BTreeMap;

    use crate::models::{MatchupPeriod, ScheduleSettings};
    use crate::wire;

    let mut matchup_periods = BTreeMap::new();
    for i in 1..=7 {
        matchup_periods.insert(
            i,
            MatchupPeriod {
                id: i,
                scoring_periods: vec![
                    u16::try_from(i * 2 - 1).unwrap(),
                    u16::try_from(i * 2).unwrap(),
                ],
            },
        );
    }
    let schedule = ScheduleSettings {
        matchup_period_count: Some(7),
        matchup_period_length: Some(2),
        playoff_matchup_period_length: Some(1),
        playoff_team_count: Some(4),
        divisions: Vec::new(),
        matchup_periods,
    };
    // (18 - 7*2) / 1 = 4, not (18 - 7) / 1 = 11.
    assert_eq!(wire::league::playoff_weeks(&schedule, 18).unwrap(), Some(4));
}

#[tokio::test]
async fn teams_use_waiver_rank_and_not_a_typo() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    mount_league(&servers.fantasy, &fixture("teams.json")).await;
    let teams = client.teams(TeamsParams::new(2025)).await.unwrap();
    assert_eq!(teams.len(), 2);
    let one = teams.iter().find(|t| t.id == 1).unwrap();
    let two = teams.iter().find(|t| t.id == 2).unwrap();
    assert_eq!(one.waiver_rank, Some(7));
    assert_eq!(two.waiver_rank, Some(4));
    assert!(fixture("teams.json").contains("waiverRank"));
    assert!(!fixture("teams.json").contains("wavierRank"));
}

#[tokio::test]
async fn roster_for_week_returns_entries() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    mount_league(&servers.fantasy, &fixture("roster.json")).await;
    let rosters = client
        .roster_for_week(RosterParams::new(2025, 1))
        .await
        .unwrap();
    assert_eq!(rosters.len(), 2);
    assert!(!rosters[0].entries.is_empty());
    let entry = &rosters[0].entries[0];
    assert_ne!(
        format!("{:?}", entry.lineup_slot),
        format!("{:?}", entry.player.position),
        "defaultPositionId is not lineupSlotId"
    );
}
