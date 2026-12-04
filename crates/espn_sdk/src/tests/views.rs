use serde_json::{json, Value};
use wiremock::matchers::{method, path, query_param, query_param_is_missing};
use wiremock::{Match, Mock, MockServer, Request};

use crate::tests::{fixture, json_ok, Servers};
use crate::{HistoryBody, MatchupParams, SeasonParams, StandingsParams};

fn league() -> &'static str {
    "/apis/v3/games/ffl/seasons/2026/segments/0/leagues/123456"
}

struct FilterIs(Value);

impl Match for FilterIs {
    fn matches(&self, request: &Request) -> bool {
        request
            .headers
            .get("x-fantasy-filter")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| serde_json::from_str::<Value>(s).ok())
            .is_some_and(|v| v == self.0)
    }
}

struct NoFilter;

impl Match for NoFilter {
    fn matches(&self, request: &Request) -> bool {
        !request.headers.contains_key("x-fantasy-filter")
    }
}

pub(super) fn with_unknown(name: &str) -> String {
    let mut body: Value = serde_json::from_str(&fixture(name)).unwrap();
    let target = match body.as_array_mut() {
        Some(items) => &mut items[0],
        None => &mut body,
    };
    target["zzUnknownKey"] = json!({"kept": true});
    body.to_string()
}

pub(super) fn kept(extras: &crate::payload::Extras) -> bool {
    extras.get("zzUnknownKey") == Some(&json!({"kept": true}))
}

pub(super) async fn mount_view(
    server: &MockServer,
    route: &str,
    view: &str,
    filter: Option<Value>,
    body: String,
) {
    let mock = Mock::given(method("GET"))
        .and(path(route))
        .and(query_param("view", view))
        .and(query_param_is_missing("seasonId"));
    let mock = match filter {
        Some(f) => mock.and(FilterIs(f)),
        None => mock.and(NoFilter),
    };
    mock.respond_with(json_ok(&body))
        .expect(1)
        .mount(server)
        .await;
}

fn one(body: HistoryBody<crate::payload::League>) -> crate::payload::League {
    match body {
        HistoryBody::One(league) => league,
        HistoryBody::Many(_) => panic!("modern body must stay one object"),
    }
}

fn current_period() -> Value {
    json!({"schedule": {"filterCurrentMatchupPeriod": {"value": true}}})
}

#[tokio::test]
async fn matchup_body_sends_the_period_filter() {
    let s = Servers::start().await;
    let filter = json!({"schedule": {"filterMatchupPeriodIds": {"value": [13]}}});
    mount_view(
        &s.fantasy,
        league(),
        "mMatchup",
        Some(filter),
        with_unknown("matchup.json"),
    )
    .await;
    let league = one(s
        .client(123456)
        .matchup_body(MatchupParams::new(2026, 13))
        .await
        .unwrap());
    let side = league.schedule[0].away.as_ref().unwrap();
    assert!(side.games_played.is_some());
    assert!(side.roster_for_matchup_period.is_some());
    assert!(kept(&league.extras));
}

#[tokio::test]
async fn current_scoreboard_body_reads_live_sides() {
    let s = Servers::start().await;
    mount_view(
        &s.fantasy,
        league(),
        "mScoreboard",
        Some(current_period()),
        with_unknown("current_scoreboard.json"),
    )
    .await;
    let league = one(s
        .client(123456)
        .current_scoreboard_body(SeasonParams::new(2026))
        .await
        .unwrap());
    let side = league.schedule[0].home.as_ref().unwrap();
    assert!(side.win_probability.is_some());
    assert!(side.cumulative_score_live.is_some());
    assert!(kept(&league.extras));
}

#[tokio::test]
async fn standings_body_reads_simulation_results() {
    let s = Servers::start().await;
    mount_view(
        &s.fantasy,
        league(),
        "mStandings",
        None,
        with_unknown("standings.json"),
    )
    .await;
    let league = one(s
        .client(123456)
        .standings_body(StandingsParams::new(2026))
        .await
        .unwrap());
    let sim = league.teams[0].current_simulation_results.as_ref().unwrap();
    assert!(sim.playoff_pct.is_some());
    assert!(sim.mode_record.as_ref().unwrap().wins.is_some());
    assert!(league.teams[0].playoff_clinch_type.is_some());
    assert!(kept(&league.extras));
}

#[tokio::test]
async fn standings_maps_teams_in_seed_order() {
    let s = Servers::start().await;
    mount_view(
        &s.fantasy,
        league(),
        "mStandings",
        None,
        fixture("standings.json"),
    )
    .await;
    let teams = s
        .client(123456)
        .standings(StandingsParams::new(2026))
        .await
        .unwrap();
    assert_eq!(teams.len(), 2);
    let seeds: Vec<u32> = teams.iter().map(|t| t.playoff_seed.unwrap()).collect();
    let mut sorted = seeds.clone();
    sorted.sort_unstable();
    assert_eq!(seeds, sorted);
}

#[tokio::test]
async fn live_scoring_body_reads_status_and_schedule() {
    let s = Servers::start().await;
    mount_view(
        &s.fantasy,
        league(),
        "mLiveScoring",
        None,
        with_unknown("live_scoring.json"),
    )
    .await;
    let league = one(s
        .client(123456)
        .live_scoring_body(SeasonParams::new(2026))
        .await
        .unwrap());
    assert!(league
        .status
        .as_ref()
        .unwrap()
        .requested_matchup_period_id
        .is_some());
    assert!(!league.schedule.is_empty());
    assert!(kept(&league.extras));
}

#[tokio::test]
async fn pending_transactions_body_reads_pending_rows() {
    let s = Servers::start().await;
    mount_view(
        &s.fantasy,
        league(),
        "mPendingTransactions",
        None,
        with_unknown("pending_transactions.json"),
    )
    .await;
    let league = one(s
        .client(123456)
        .pending_transactions_body(SeasonParams::new(2026))
        .await
        .unwrap());
    let pending = &league.pending_transactions[0];
    assert!(pending.sub_order.is_some());
    assert!(pending.skip_transaction_counters.is_some());
    assert!(!pending.items.is_empty());
    assert!(kept(&league.extras));
}

#[tokio::test]
async fn positional_ratings_body_reads_ratings_by_opponent() {
    let s = Servers::start().await;
    mount_view(
        &s.fantasy,
        league(),
        "mPositionalRatings",
        None,
        with_unknown("positional_ratings.json"),
    )
    .await;
    let league = one(s
        .client(123456)
        .positional_ratings_body(SeasonParams::new(2026))
        .await
        .unwrap());
    let ratings = &league
        .position_against_opponent
        .as_ref()
        .unwrap()
        .positional_ratings;
    let first = ratings.values().next().unwrap();
    assert!(first.average.is_some());
    assert!(first
        .ratings_by_opponent
        .values()
        .next()
        .unwrap()
        .rank
        .is_some());
    assert!(kept(&league.extras));
}

#[tokio::test]
async fn top_performers_body_sends_the_current_period_filter() {
    let s = Servers::start().await;
    mount_view(
        &s.fantasy,
        league(),
        "mTopPerformers",
        Some(current_period()),
        with_unknown("current_scoreboard.json"),
    )
    .await;
    let league = one(s
        .client(123456)
        .top_performers_body(SeasonParams::new(2026))
        .await
        .unwrap());
    let side = league.schedule[0].home.as_ref().unwrap();
    assert!(side.total_projected_points.is_some());
    assert!(kept(&league.extras));
}
