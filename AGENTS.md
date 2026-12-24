# espn_sdk

Personal open-source project. Keep work data and work credentials out of this repo.

## Product

Unofficial ESPN Fantasy Football SDK. Reads only. No password login. No lineup, waiver, or trade writes.

The Rust API returns the typed ESPN body for one response. History stays an array. One kona request stays one page. Unknown keys stay in `extras`. A type flip of a known field is a decode error.

The nicer models are mapped from that body. They may unwrap history, join pages, skip a bad sibling row, and choose a point total.

Python and JavaScript expose the passthrough bodies by default, as the exact text ESPN sent (`Client::text`), never re-serialized. The mapped models are an explicit opt-in through `client.models()`. They serialize without `raw`. `just types` writes their Python and TypeScript types from the Rust structs, and `just check` fails when those are stale. The Python package is `crates/espn_sdk_py/python/espn_sdk`: `types.py` holds the result types, `_native.pyi` types the compiled module, and `__init__.py` exports both. TypeScript types ship in the napi-rs `index.d.ts`, which starts with `types.d.ts`.

Cookies stay in memory. They are sent only to the fantasy origins, `lm-api-reads.fantasy.espn.com` and `lm-api-communication.fantasy.espn.com`, never to `site.api.espn.com`. The library never reads the environment, so a proxy is an explicit `with_proxy` URL.

## Rules

- Do not set a subagent model.
- Prefer performance-first code: `smol_str`, `Box`, `Cow`, tokio.
- Parallel work uses a worktree. The primary clone stays on `main`.
- No code comments.
- Tests stay beside the code, not inside it. A test must fail if its invariant breaks.
- Files stay under 500 lines where a split is straightforward.
- `Justfile` is the command surface. GitHub workflows stay minimal and call `just`.
- The workspace is `crates/espn_sdk`, `crates/espn_sdk_py`, `crates/espn_sdk_node`, and `playground`.

## Checks

- `just check`
- `just smoke` builds the Python and Node packages and calls them through `scripts/fake_espn.py`, a local HTTPS proxy that answers from the fixtures.
- `just scrub-fixture <in> <out> [--trim N] [--keep k1,k2] [--drop k1,k2]` anonymizes an ESPN body before it becomes a fixture. Never commit a raw ESPN body. `every_fixture_is_scrubbed` fails on a real member GUID, member or team name, league name, or message text, and on any league id other than the fake 123456 in a `leagueId`, `leagueIds`, URL, or league `id`.
- `just try` builds all three SDKs and makes a short live read with each through the `quick_look` examples. `just latest` pulls `main` first. Only the read commands see `.env`, never the build steps.
- `just live-check` runs every passthrough and mapped read serially, with a short pause, and reports every failure at the end. Exit 1 means a read failed. Exit 2 means the setup is wrong. With no league variables set it runs only the public reads.
- Activity and the message board pass on any successful body. An empty topic list is a pass.
- On failure, `scripts/open-read-issue.sh` opens or comments on one issue. It does not print cookies.
- `just package` mirrors the release locally: `cargo package`, a maturin wheel and sdist, and `npm pack --dry-run`. It publishes nothing.
- `.github/workflows/release.yml` builds on a `v*` tag push or a manual run. A manual run builds every target and publishes nothing. Only a plain `vX.Y.Z` tag push publishes. Every publish job waits for every build. Each one skips a version that is already on its registry, so a failed release can be re-run. Actions are pinned by commit SHA. It publishes to crates.io, PyPI, and npm with trusted publishing from the `release` environment. It holds no tokens. Each publish job fails when the tag differs from that package's version (`just check-version <tag>`).
- npm gets one `espn-sdk` package that bundles all five `espn-sdk.<triple>.node` binaries. There are no per-platform packages.
- GitHub live checks run the league reads only when the repository secrets are set. Do not copy cookies into those secrets unless asked.

## Learnings

- ESPN has no public schema. The typed payload is the passthrough. The mapped model is the convenience layer.
- ESPN's web client reads `/communication/` views from `lm-api-communication.fantasy.espn.com`. The same path on `lm-api-reads` returns 404.
- On 2026-12-04 the live check, run with season 2025 while the league was in its 2026 season, got 404 for `kona_league_communication` on the communication host. ESPN's own client read season 2026 there with 200. The live check default season is now 2026. With season 2026 every read passed on 2026-12-04.
- Season 2026 bodies carry `cumulativeScore.scoreByStat: null` for unplayed matchups and a member GUID string in a settings message's `from`. Both are typed: `Option<BTreeMap>` and `MessageTarget.member_id`.
- PyPI treats `-` and `_` as the same name. npm does not. A publish name has to be free on crates.io, PyPI, and npm under the spelling each registry uses.
- `espnff` is taken on PyPI. `espn-ff` is taken on npm. `espn-api` is taken on PyPI and npm.
- As of 2026-12-03, `espn_ff` returned not found on crates.io, PyPI, and npm. That is a name check, not a publish.
- On 2026-12-04, `espn_sdk` on crates.io, `espn-sdk` on PyPI, and `espn-sdk` on npm each held a 0.0.1 placeholder owned by `aksheyd`. Releases go out as `espn_sdk`, `espn-sdk`, and `espn-sdk`.
- cwendt94/espn-api covers fantasy football and basketball. Its own page says hockey, baseball, and WNBA are in development. This SDK stays on fantasy football reads unless that scope changes.
- On 2026-12-24, maturin 1.17.0 filled the release runner's disk. It packs the sdist output folder into the sdist when that folder is inside the crate. The sdist now goes to `target/sdist`, and the release pins maturin.
- On 2026-12-24, `seasons/{season}/segments/0/leaguedefaults/3` returned default scoring and `kona_player_info` with no league and no cookies. `data/stats.yaml` was checked against 45,365 weekly stat lines from it. `tests/stats.rs` keeps 27 of those lines.
- ESPN rejects an unknown value in an `X-Fantasy-Filter` enum with a 400 that lists every accepted value. The transaction types came from that list on 2026-12-24.
- Activity `from`, `to`, and `for` change meaning with `messageTypeId`. In a drop, `to` is the team that dropped the player. In type 239, that team is `for` and `from` is a lineup slot.
