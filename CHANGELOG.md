# Changelog

## Unreleased

Added:

- Player stats, projections, and player cards on a public client, with no league and no cookies. `with_scoring` picks ESPN's PPR (the default) or standard scoring.
- Optional filters for players, free agents, and projections: position, NFL team, player id, name, sort, and limit. Without one, a read sends what it always sent.

Fixed:

- Stat names. In 0.2.1 and earlier, most kicking and defense stats, and some passing, rushing, and receiving ones, had the wrong name. Sacks were called a missed field goal. This changes `stat` in the scoring items of `client.models().league()`, and `Stat` in Rust. Stat ids and the `*_body` reads were always right.
- Every stat id ESPN uses, 0 to 234, now has a name.
- A joined player read no longer stops early when ESPN sends a broken row on a full page.

Changed:

- Rust: `PlayersParams`, `FreeAgentsParams`, and `ProjectionsParams` hold a filter, so they are `Clone` but no longer `Copy`.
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
