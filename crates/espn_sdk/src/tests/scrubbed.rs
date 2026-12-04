use serde_json::Value;

#[derive(serde::Deserialize)]
struct Cfg {
    fake_league_id: i64,
    fake_guid_prefix: String,
    league_name: String,
    logo: String,
    message: String,
    author: String,
    member_prefix: String,
    team_name_prefix: String,
    team_abbrev_prefix: String,
    team_location: String,
}

fn cfg() -> &'static Cfg {
    static CFG: std::sync::OnceLock<Cfg> = std::sync::OnceLock::new();
    CFG.get_or_init(|| {
        let path = format!("{}/tests/scrub.json", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    })
}

fn fixtures() -> Vec<(String, Value)> {
    let dir = format!("{}/tests/fixtures", env!("CARGO_MANIFEST_DIR"));
    let mut out: Vec<(String, Value)> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&p).unwrap();
            let value =
                serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name} is not JSON: {e}"));
            (name, value)
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn fake_id() -> String {
    cfg().fake_league_id.to_string()
}

fn league_ids_in_text(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(at) = rest.find("leagueId") {
        rest = &rest[at + "leagueId".len()..];
        let tail = rest.strip_prefix('s').unwrap_or(rest);
        let end = tail
            .find(|c: char| c.is_ascii_alphabetic() || c == '&' || c == '}')
            .unwrap_or(tail.len());
        out.extend(
            tail[..end]
                .split(|c: char| !c.is_ascii_digit())
                .filter(|run| !run.is_empty()),
        );
        rest = &tail[end..];
    }
    out
}

fn league_id_value_ok(v: &Value) -> bool {
    match v {
        Value::Array(items) => items.iter().all(league_id_value_ok),
        Value::Number(n) => n.to_string() == fake_id(),
        Value::String(s) => s == &fake_id(),
        Value::Null => true,
        _ => false,
    }
}

fn guid_core(s: &str) -> Option<&str> {
    let core = s
        .strip_prefix('{')
        .and_then(|x| x.strip_suffix('}'))
        .unwrap_or(s);
    let shaped = core.len() == 36
        && core.char_indices().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_hexdigit(),
        });
    shaped.then_some(core)
}

fn is_fake_guid(core: &str) -> bool {
    core.strip_prefix(cfg().fake_guid_prefix.as_str())
        .is_some_and(|rest| rest.bytes().all(|b| b.is_ascii_digit()))
}

fn numbered(s: &str, prefix: &str) -> bool {
    s.strip_prefix(prefix)
        .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
}

#[derive(Clone, Copy, PartialEq)]
enum Ctx {
    Plain,
    Member,
    Team,
    Topic,
}

fn check(v: &Value, key: &str, ctx: Ctx, path: &str, bad: &mut Vec<String>) {
    match v {
        Value::Object(map) => {
            if map.contains_key("notificationSettings") {
                bad.push(format!("{path}: notificationSettings kept"));
            }
            for (k, x) in map {
                if (k == "leagueId" || k == "leagueIds") && !league_id_value_ok(x) {
                    bad.push(format!("{path}.{k}: league id is not the fake id"));
                }
                let child = if ctx == Ctx::Topic || k == "topicsByType" {
                    Ctx::Topic
                } else {
                    Ctx::Plain
                };
                check(x, k, child, &format!("{path}.{k}"), bad);
            }
            match ctx {
                Ctx::Member => member(map, path, bad),
                Ctx::Team => team(map, path, bad),
                Ctx::Topic => topic(map, path, bad),
                Ctx::Plain => {}
            }
        }
        Value::Array(items) => {
            let child = match key {
                "members" => Ctx::Member,
                "teams" => Ctx::Team,
                "topics" | "messages" => Ctx::Topic,
                _ if ctx == Ctx::Topic => Ctx::Topic,
                _ => Ctx::Plain,
            };
            for (i, x) in items.iter().enumerate() {
                check(x, key, child, &format!("{path}[{i}]"), bad);
            }
        }
        Value::String(s) => {
            if let Some(core) = guid_core(s) {
                if !is_fake_guid(core) {
                    bad.push(format!("{path}: GUID outside the fake set"));
                }
            }
            if league_ids_in_text(s).iter().any(|id| *id != fake_id()) {
                bad.push(format!("{path}: leagueId in text is not the fake id"));
            }
        }
        _ => {}
    }
}

fn str_field<'a>(map: &'a serde_json::Map<String, Value>, k: &str) -> Option<&'a str> {
    map.get(k).and_then(Value::as_str)
}

fn member(map: &serde_json::Map<String, Value>, path: &str, bad: &mut Vec<String>) {
    for k in ["displayName", "firstName", "lastName"] {
        if let Some(s) = str_field(map, k) {
            if !numbered(s, &cfg().member_prefix) {
                bad.push(format!("{path}.{k}: member name is not a placeholder"));
            }
        }
    }
}

fn team(map: &serde_json::Map<String, Value>, path: &str, bad: &mut Vec<String>) {
    let c = cfg();
    for (k, ok) in [
        (
            "name",
            numbered as fn(&str, &str) -> bool,
            c.team_name_prefix.as_str(),
        ),
        ("abbrev", numbered, c.team_abbrev_prefix.as_str()),
        ("location", |s, want| s == want, c.team_location.as_str()),
        ("nickname", |s, _| s.bytes().all(|b| b.is_ascii_digit()), ""),
        ("logo", |s, want| s == want, c.logo.as_str()),
    ]
    .map(|(k, f, want)| (k, move |s: &str| f(s, want)))
    {
        if let Some(s) = str_field(map, k) {
            if !ok(s) {
                bad.push(format!("{path}.{k}: team field is not a placeholder"));
            }
        }
    }
}

fn topic(map: &serde_json::Map<String, Value>, path: &str, bad: &mut Vec<String>) {
    for k in ["content", "message", "title", "text", "body"] {
        if let Some(s) = str_field(map, k) {
            if s != cfg().message {
                bad.push(format!("{path}.{k}: message text is not a placeholder"));
            }
        }
    }
    if let Some(s) = str_field(map, "author") {
        if s != cfg().author && guid_core(s).is_none() {
            bad.push(format!("{path}.author: author is not a placeholder"));
        }
    }
}

fn league_root(v: &Value, path: &str, bad: &mut Vec<String>) {
    let Some(map) = v.as_object() else { return };
    if !map.contains_key("seasonId") {
        return;
    }
    if let Some(id) = map.get("id").and_then(Value::as_i64) {
        if id != cfg().fake_league_id {
            bad.push(format!("{path}.id: league id is not the fake id"));
        }
    }
    if let Some(name) = map
        .get("settings")
        .and_then(|s| s.get("name"))
        .and_then(Value::as_str)
    {
        if name != cfg().league_name {
            bad.push(format!(
                "{path}.settings.name: league name is not a placeholder"
            ));
        }
    }
}

fn violations(name: &str, value: &Value) -> Vec<String> {
    let mut bad = Vec::new();
    check(value, "", Ctx::Plain, name, &mut bad);
    match value {
        Value::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                league_root(item, &format!("{name}[{i}]"), &mut bad);
            }
        }
        other => league_root(other, name, &mut bad),
    }
    bad
}

#[test]
fn every_fixture_is_scrubbed() {
    let all = fixtures();
    assert!(all.len() > 20, "fixtures dir not found");
    let bad: Vec<String> = all
        .iter()
        .flat_map(|(name, value)| violations(name, value))
        .collect();
    assert!(
        bad.is_empty(),
        "unscrubbed fixture data:\n{}",
        bad.join("\n")
    );
}

#[test]
fn the_scrub_check_catches_real_values() {
    let cases = [
        r#"{"members":[{"id":"{A0000000-0000-0000-0000-000000000001}"}]}"#,
        r#"{"members":[{"displayName":"jdoe42"}]}"#,
        r#"{"teams":[{"id":1,"name":"Gridiron Gang"}]}"#,
        r#"{"teams":[{"id":1,"abbrev":"GG"}]}"#,
        r#"{"teams":[{"id":1,"logo":"https://cdn.example.com/a.png"}]}"#,
        r#"{"topics":[{"content":"see you sunday"}]}"#,
        r#"{"topics":[{"author":"Jane Doe"}]}"#,
        r#"{"topicsByType":{"MSG_BOARD":[{"messages":[{"content":"hi"}]}]}}"#,
        r#"{"members":[{"notificationSettings":[]}]}"#,
        r#"{"seasonId":2025,"id":42,"settings":{"name":"Example League"}}"#,
        r#"{"seasonId":2025,"id":123456,"settings":{"name":"Office League"}}"#,
        r#"[{"seasonId":2017,"id":123456,"settings":{"name":"Office League"}}]"#,
        r#"[{"seasonId":2017,"id":4242424,"settings":{"name":"Example League"}}]"#,
        r#"{"leagueId":424242}"#,
        r#"{"leagueId":"424242"}"#,
        r#"{"leagueIds":[123456,424242]}"#,
        r#"{"url":"https://fantasy.espn.com/football/league?leagueId=424242"}"#,
        r#"{"url":"https://fantasy.espn.com/football/league?seasonId=2026&leagueId=1234567&x=1"}"#,
        r#"{"flag":"{\"leagueIds\":[123456,4242424]}"}"#,
    ];
    for case in cases {
        let value: Value = serde_json::from_str(case).unwrap();
        assert!(
            !violations("case", &value).is_empty(),
            "check missed: {case}"
        );
    }
    let clean: Value = serde_json::from_str(
        r#"{"seasonId":2025,"id":123456,"settings":{"name":"Example League"},
            "members":[{"id":"{00000000-0000-0000-0000-000000000001}","displayName":"member1"}],
            "teams":[{"id":3,"name":"Team 3","abbrev":"T3","location":"Team","nickname":"3","logo":"https://example.invalid/logo.png"}],
            "topics":[{"author":"member","content":"message text"}],
            "leagueId":123456,
            "link":"https://fantasy.espn.com/football/league?leagueId=123456&seasonId=2026",
            "flag":"{\"leagueIds\":[123456,123456]}"}"#,
    )
    .unwrap();
    assert_eq!(violations("clean", &clean), Vec::<String>::new());
}
