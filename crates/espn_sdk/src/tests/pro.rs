use crate::nfl_team::NflTeam;
use crate::tests::{fixture, json_ok, Servers};
use crate::{ProScheduleParams, ProTeamsParams};
use wiremock::matchers::{method, path_regex, query_param};
use wiremock::Mock;

#[tokio::test]
async fn pro_teams_maps_fa_and_forces_wsh() {
    let servers = Servers::start().await;
    let client = servers.public();
    Mock::given(method("GET"))
        .and(path_regex(r"^/apis/v3/games/ffl/seasons/2025$"))
        .and(query_param("view", "proTeamSchedules_wl"))
        .respond_with(json_ok(&fixture("pro_teams.json")))
        .mount(&servers.fantasy)
        .await;
    let teams = client.pro_teams(ProTeamsParams::new(2025)).await.unwrap();
    let fa = teams.iter().find(|t| t.espn_id == 0).unwrap();
    assert_eq!(fa.team, None);
    let wsh = teams.iter().find(|t| t.espn_id == 28).unwrap();
    assert_eq!(wsh.team, Some(NflTeam::Wsh));
    assert_eq!(wsh.abbrev.as_str(), "WSH");
}

#[tokio::test]
async fn pro_schedule_lists_games() {
    let servers = Servers::start().await;
    let client = servers.public();
    Mock::given(method("GET"))
        .and(path_regex(r"^/apis/v3/games/ffl/seasons/2025$"))
        .respond_with(json_ok(&fixture("pro_teams.json")))
        .mount(&servers.fantasy)
        .await;
    let sched = client
        .pro_schedule(ProScheduleParams::new(2025))
        .await
        .unwrap();
    assert_eq!(sched.season, 2025);
    assert!(!sched.games.is_empty());
    assert_eq!(sched.games[0].start.offset(), time::UtcOffset::UTC);
}
