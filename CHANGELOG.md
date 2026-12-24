# Changelog

## 0.3.1

Added:

- Python: the result types, such as `League` and `Player`, can be imported from `espn_sdk` when a program runs. Before, only a type checker could see them.
- Every method has a short description, shown by `help()` in Python and by editors in all three languages.

Fixed:

- `player_card` for a player id ESPN does not have fails with `PLAYER_NOT_FOUND`, which is a `NotFoundError` in Python. Before, it was `DECODE`, which means ESPN changed something.
- Node: a negative `limit` in a player filter is refused. Before, it was ignored.
- Requests name the real SDK version in `User-Agent`. They said 0.2 until now.

Changed:

- `serde_json` is at least 1.0.157, which fixes [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650): a deeply nested response could crash the program. Every other locked dependency is updated too.

## 0.3.0

Python and Node code written for 0.2 keeps working, but stat names in the models change because the old ones were wrong. Rust code may need a small change; see Changed.

Added:

- `models().current_week()`, and `current_week()` in Rust: the season and week ESPN is in now. `game_body()` returns the raw body. No league needed.
- `Client.stat_names()` in Python, `Client.statNames()` in Node, and `stat_names()` in Rust: the name of every ESPN stat id.
- Rust: `Client::text` returns the exact JSON text of any `*_body` read.
- `action` on each `recent_activity` message: `free_agent_added`, `waiver_added`, `dropped`, or `traded`.
- Player stats, projections, and player cards on a public client, with no league and no cookies. `with_scoring` picks ESPN's PPR (the default) or standard scoring.
- Optional filters for players, free agents, and projections: position, NFL team, player id, name, sort, and limit. Without one, a read sends what it always sent.

Fixed:

- `player_card` left out a week for a player with 17 games in a season. It now asks ESPN for 18 weeks instead of 16.
- `nfl_scoreboard` silently stopped at 100 games on a long date window, or failed with HTTP 504. The mapped read now splits a window over 7 days and joins the parts, up to 366 days. A part that ESPN fails with a 5xx is read again as two halves. `nfl_scoreboard_body` is still one request, so keep its window to about a week.
- One unreadable betting line no longer removes the game, and one broken draft pick no longer fails `draft` and `league`.
- A player `name` with an accent, such as `Piñeiro`, matched nobody.
- `nfl_scoreboard` and `nfl_scoreboard_body` failed with `DECODE` on any window with an upcoming game, because ESPN sends an empty score before kickoff. In the model, `score` is now null until then.
- Python and Node: every `*_body` read now returns the exact text ESPN sent. Before, the body was written out again, which added empty fields, turned `4` into `4.0`, and could change the last digit of a decimal.
- Stat names. In 0.2.1 and earlier, most kicking and defense stats, and some passing, rushing, and receiving ones, had the wrong name. Sacks were called a missed field goal. This changes `stat` in the scoring items of `client.models().league()`, and `Stat` in Rust. Stat ids and the `*_body` reads were always right.
- Every stat id ESPN uses, 0 to 234, now has a name.
- A joined player read no longer stops early when ESPN sends a broken row on a full page.
- Trade proposals. The SDK asked ESPN for `TRADE_PROPOSE`, which ESPN rejects. The type is `TRADE_PROPOSAL`. In Rust it is now `TransactionType::TradeProposal`.
- Every transaction type ESPN accepts now has a name, such as `DRAFT` and `ROSTER`, instead of `Unknown`.
- `recent_activity` put the team that dropped a player in `to_team_id`, and could put a lineup slot in `from_team_id`. A drop now has only `from_team_id`.
- One broken player no longer removes the whole matchup from `boxscores`.
- Lineup slot 25 is `Rookie` instead of `Unknown(25)`.

Changed:

- `target` in an activity message is null when `action` is null. ESPN reuses those fields for things that are not players.
- Rust: `PlayersParams`, `FreeAgentsParams`, and `ProjectionsParams` hold a filter, so they are `Clone` but no longer `Copy`.
- `nfl_scoreboard` refuses a window over 366 days with `INVALID_DATE_WINDOW`.
- Rust: `NflCompetitor.score` is `Option<f64>`.
- Rust: `Stat` variants that named a stat wrongly are renamed or moved to the right ESPN id. `Stat::DefSack` is now id 99. A variant that no longer exists is a compile error, but check any `Stat` you use: some kept their name and now return the right number.

## 0.2.1

0.2.0 was tagged but never published, because its release build failed. 0.2.1 is the first release with these changes.

Python and Node code written for 0.1 keeps working. Rust code that matches on `Error` may need a small change.

Added:

- `client.models()` in Python and Node: small typed results instead of the ESPN body. The `*_body` reads are still the default. Rust's mapped models now implement `Serialize`.
- Error codes, the same in every language. Python has an exception class for each kind of failure, all under `EspnError`, which is a `RuntimeError`. Node errors carry `code`, `status`, `retryAfter`, and `field`. See [docs/errors.md](docs/errors.md).
- `with_proxy(url)` and `with_max_retries(n)` on the client.
- An activity limit and a transaction type filter in Python and Node.

Changed:

- Brief failures are retried up to twice by default. `with_max_retries(0)` turns that off.
- A decode error names the ESPN field that changed, never its value.
- Rust: `Error` is `#[non_exhaustive]`, so a `match` needs a `_` arm.
- Rust: `Error::RateLimited` now holds `retry_after`. Match it as `Error::RateLimited { .. }`.

Fixed:

- Node: `withCookies` no longer throws while a read is running. Each read uses the settings it started with.
