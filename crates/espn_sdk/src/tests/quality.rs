//! Quality gates: no hand-written consts, typed payloads, extras, resilience.

use std::path::Path;

use serde_json::Value;

use crate::payload;
use crate::tests::fixture;

fn src_rs_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_dir() {
            src_rs_files(&path, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

#[test]
fn src_has_no_hand_written_const_items() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    src_rs_files(&root, &mut files);
    let mut hits = Vec::new();
    for path in &files {
        let text = std::fs::read_to_string(path).unwrap();
        for (i, line) in text.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") {
                continue;
            }
            let item = trimmed
                .strip_prefix("pub(crate) ")
                .or_else(|| trimmed.strip_prefix("pub "))
                .unwrap_or(trimmed);
            if item.starts_with("const ") {
                hits.push(format!("{}:{}: {trimmed}", path.display(), i + 1));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "hand-written const in src; values belong in data/*.yaml:\n{}",
        hits.join("\n")
    );
}

fn dropped_keys(original: &Value, serialized: &Value, path: &str, out: &mut Vec<String>) {
    match (original, serialized) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, v) in a {
                match b.get(k) {
                    None => out.push(format!("{path}{k}")),
                    Some(sv) => dropped_keys(v, sv, &format!("{path}{k}."), out),
                }
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            for (i, v) in a.iter().enumerate() {
                match b.get(i) {
                    None => out.push(format!("{path}{i}")),
                    Some(sv) => dropped_keys(v, sv, &format!("{path}{i}."), out),
                }
            }
        }
        _ => {}
    }
}

fn extras_block(debug: &str, open_at: usize) -> Option<&str> {
    let bytes = debug.as_bytes();
    if open_at >= bytes.len() || bytes[open_at] != b'{' {
        return None;
    }
    let mut depth = 0;
    for (i, b) in bytes.iter().enumerate().skip(open_at) {
        match b {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&debug[open_at..=i]);
                }
            }
            _ => {}
        }
    }
    None
}

fn extras_keys_from_debug(debug: &str) -> Vec<String> {
    let mut i = 0;
    let mut found = Vec::new();
    while let Some(pos) = debug[i..].find("extras: {") {
        let open = i + pos + "extras: ".len();
        if let Some(block) = extras_block(debug, open) {
            if block != "{}" {
                for piece in block.split('"').skip(1).step_by(2) {
                    if piece.chars().any(|c| c.is_ascii_alphabetic() || c == '_') {
                        found.push(piece.to_string());
                    }
                }
            }
            i = open + block.len();
        } else {
            break;
        }
    }
    found
}

fn check_typed<T>(name: &str, parsed: T, problems: &mut Vec<String>)
where
    T: serde::Serialize + std::fmt::Debug,
{
    let original: Value = serde_json::from_str(&fixture(name)).unwrap();
    let serialized = serde_json::to_value(&parsed).expect("serialize");
    let mut dropped = Vec::new();
    dropped_keys(&original, &serialized, "", &mut dropped);
    if !dropped.is_empty() {
        problems.push(format!("{name} dropped keys: {}", dropped.join(", ")));
    }
    let extras = extras_keys_from_debug(&format!("{parsed:#?}"));
    if !extras.is_empty() {
        let mut extras = extras;
        extras.sort();
        extras.dedup();
        problems.push(format!("{name} extras: {}", extras.join(", ")));
    }
}

fn parse_fixture<T: serde::de::DeserializeOwned>(name: &str) -> T {
    serde_json::from_str(&fixture(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn recorded_fixtures_have_no_untyped_keys() {
    let mut problems = Vec::new();
    check_typed(
        "league_settings.json",
        parse_fixture::<payload::League>("league_settings.json"),
        &mut problems,
    );
    {
        let v: Value = serde_json::from_str(&fixture("history_2017.json")).unwrap();
        let first = v.as_array().unwrap()[0].clone();
        let parsed: payload::League = serde_json::from_value(first).unwrap();
        let extras = extras_keys_from_debug(&format!("{parsed:#?}"));
        if !extras.is_empty() {
            problems.push(format!("history_2017.json extras: {}", extras.join(", ")));
        }
    }
    for name in [
        "teams.json",
        "roster.json",
        "matchup_score.json",
        "boxscore.json",
        "boxscore_bye.json",
        "boxscore_live0.json",
        "draft.json",
        "transactions.json",
        "league_empty_periods.json",
        "league_playoff_len0.json",
    ] {
        check_typed(name, parse_fixture::<payload::League>(name), &mut problems);
    }
    for name in ["kona_players.json", "kona_empty.json", "player_card.json"] {
        check_typed(
            name,
            parse_fixture::<payload::KonaBody>(name),
            &mut problems,
        );
    }
    check_typed(
        "players_wl.json",
        parse_fixture::<payload::PlayersWl>("players_wl.json"),
        &mut problems,
    );
    check_typed(
        "pro_teams.json",
        parse_fixture::<payload::SeasonBody>("pro_teams.json"),
        &mut problems,
    );
    check_typed(
        "nfl_scoreboard.json",
        parse_fixture::<payload::NflScoreboard>("nfl_scoreboard.json"),
        &mut problems,
    );
    check_typed(
        "communication_topics.json",
        parse_fixture::<payload::CommunicationBody>("communication_topics.json"),
        &mut problems,
    );
    check_typed(
        "message_board.json",
        parse_fixture::<payload::CommunicationBody>("message_board.json"),
        &mut problems,
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn extra_key_lands_in_extras_and_does_not_fail() {
    let mut body: Value = serde_json::from_str(&fixture("league_settings.json")).unwrap();
    body.as_object_mut()
        .unwrap()
        .insert("brandNewEspnField".into(), Value::from(1));
    let league: payload::League = serde_json::from_value(body).unwrap();
    assert_eq!(
        league.extras.get("brandNewEspnField"),
        Some(&Value::from(1))
    );
}

#[test]
fn missing_optional_is_none() {
    let league: payload::League = serde_json::from_str(r#"{"id": 1, "seasonId": 2025}"#).unwrap();
    assert_eq!(league.id, Some(1));
    assert!(league.settings.is_none());
    assert!(league.status.is_none());
    assert!(league.scoring_period_id.is_none());
}

#[test]
fn id_coerces_from_string_or_number() {
    let a: payload::League = serde_json::from_str(r#"{"id": "123456"}"#).unwrap();
    let b: payload::League = serde_json::from_str(r#"{"id": 123456}"#).unwrap();
    assert_eq!(a.id, Some(123456));
    assert_eq!(b.id, Some(123456));
}

#[test]
fn unknown_enum_id_is_unknown() {
    assert!(matches!(
        crate::position::Position::from_espn(99_001),
        crate::position::Position::Unknown(99_001)
    ));
    assert!(matches!(
        crate::position::LineupSlot::from_espn(99_002),
        crate::position::LineupSlot::Unknown(99_002)
    ));
    assert_eq!(
        crate::models::PlayerStatus::from_espn("SOMETHING_NEW"),
        crate::models::PlayerStatus::Unknown
    );
}

#[test]
fn type_flip_of_a_typed_field_is_decode() {
    let err = crate::de::from_value::<payload::League>(&serde_json::json!({"id": true}), "league")
        .unwrap_err();
    assert!(matches!(err, crate::Error::Decode(_)));
}

#[test]
fn bad_sibling_stat_does_not_drop_the_player() {
    let body = serde_json::json!({
        "players": [{
            "id": 1,
            "player": {
                "id": 1,
                "firstName": "A",
                "lastName": "B",
                "defaultPositionId": 1,
                "proTeamId": 1,
                "stats": [{
                    "seasonId": 2025,
                    "scoringPeriodId": 1,
                    "statSourceId": 0,
                    "statSplitTypeId": 1,
                    "appliedTotal": 3.0,
                    "stats": { "53": 4.0, "not-a-week": "x", "99": "bad" }
                }]
            }
        }]
    });
    let raw: payload::KonaBody = serde_json::from_value(body).unwrap();
    let players = crate::wire::player::kona_players_from_payload(raw).unwrap();
    assert_eq!(players.len(), 1);
    assert_eq!(players[0].id, 1);
    assert_eq!(players[0].receptions(2025, 1), Some(4.0));
}

#[test]
fn bad_sibling_period_does_not_fail_this_week() {
    let side: payload::MatchupSide = serde_json::from_value(serde_json::json!({
        "teamId": 1,
        "totalPointsLive": 10.0,
        "pointsByScoringPeriod": { "1": 8.0, "2": "nope", "x": 1 }
    }))
    .unwrap();
    assert_eq!(side.points_for(1, 1).unwrap(), Some(8.0));
}

#[test]
fn missing_scores_and_ids_stay_none() {
    let body = serde_json::json!({
        "players": [{
            "id": 7,
            "player": {
                "id": 7,
                "firstName": "A",
                "lastName": "B",
                "stats": [{
                    "statSourceId": 0,
                    "stats": { "53": 1.0 }
                }]
            }
        }]
    });
    let raw: payload::KonaBody = serde_json::from_value(body).unwrap();
    let players = crate::wire::player::kona_players_from_payload(raw).unwrap();
    assert_eq!(players.len(), 1);
    let player = &players[0];
    assert!(player.position.is_none());
    assert!(player.injured.is_none());
    assert_eq!(player.stats.len(), 1);
    let line = &player.stats[0];
    assert!(line.season.is_none());
    assert!(line.scoring_period.is_none());
    assert!(line.split_type.is_none());
    assert!(line.applied_total.is_none());

    let raw = crate::de::from_value(
        &serde_json::json!({
            "id": 1,
            "seasonId": 2025,
            "settings": { "name": "x", "size": 8 },
            "status": { "finalScoringPeriod": 17 }
        }),
        "league",
    )
    .unwrap();
    let league = crate::wire::league::league_from_payload(raw).unwrap();
    assert!(league.is_public.is_none());
    assert!(league.scoring_period_id.is_none());
    assert!(league.schedule.matchup_period_count.is_none());
    assert!(league.schedule.matchup_period_length.is_none());
    assert!(league.schedule.playoff_matchup_period_length.is_none());
    assert!(league.schedule.playoff_team_count.is_none());
    assert!(league.playoff_matchup_periods.is_none());
}
