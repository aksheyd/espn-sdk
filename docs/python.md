# Python

## Install

```bash
pip install espn-sdk
```

Wheels cover CPython 3.9 and later on Linux x64 and arm64, macOS x64 and arm64, and Windows x64. Linux wheels are manylinux 2_28 and need glibc 2.28 or later. musl and Alpine are not supported. Other platforms build from the source distribution and need a Rust toolchain.

## Client

```python
import espn_sdk

public = espn_sdk.Client.public()
league = espn_sdk.Client.new(league_id)
league.with_cookies(espn_s2, swid)
```

A public client reads NFL data, the season game state, and player stats and projections. Those players are scored with ESPN's default PPR rules, or standard rules after `public.with_scoring("standard")`, from season 2018 on. A league client reads one league. A private league needs `espn_s2` and `SWID`. [league-access.md](league-access.md) shows where to find them. The module never reads the environment. Cookies stay in memory and go only to ESPN's two fantasy hosts.

## Passthrough by default

Every `*_body` method is a coroutine that returns the ESPN body as a JSON string:

- The string is exactly what ESPN sent. The SDK checks the types of the fields it knows first, and raises `DecodeError` if one changed.
- A pre-2018 season returns the array ESPN sent. A modern season returns one object.
- One player page per call. `offset` selects the page.

Two reads take an extra option. `activity_body(season, limit=50)` changes how many topics ESPN returns. `transactions_body(season, start, end, week, types=["WAIVER"])` changes which transaction types it returns. The model reads take the same options. The default is 25 topics, and the types `FREEAGENT`, `WAIVER`, `WAIVER_ERROR`, and `TRADE_ACCEPT`.

## Simple models, when you ask for them

`client.models()` gives a second set of reads that return small dicts instead of the ESPN body:

```python
models = c.models()

league = await models.league(2025)
print(league["name"], league["size"])

for team in await models.teams(2025):
    print(team["name"], team["record"]["wins"], team["record"]["losses"])

for player in await models.free_agents(2025, 13):
    print(player["full_name"], player["position"], player["nfl_team"])
```

- Every key in the type is always present. A value ESPN did not send is `None`.
- Positions, lineup slots, NFL teams, and stats are names such as `"QB"` and `"KC"`. Keys of `stats` and `applied_stats` are ESPN stat ids as strings.
- Dates are ISO 8601 strings in UTC.
- One call can make several requests. `players`, `free_agents`, and `projections` join every page. `transactions(season, start, end)` reads each week in the range. A row ESPN sent broken can be skipped.
- Fields the model leaves out are only in the body. Use the `*_body` read for those.
- Cookies, proxy, and retry settings are shared with the client.

`espn_sdk.pyi` types each result as a `TypedDict`, such as `League` or `Team`. Those names exist for type checkers only, so import them under `typing.TYPE_CHECKING`.

`stats` is keyed by ESPN stat id, here and in the raw body. `Client.stat_names()` turns ids into names:

```python
names = espn_sdk.Client.stat_names()
named = {names.get(id, id): value for id, value in line["stats"].items()}
```

## Reads

```python
import asyncio, json
import espn_sdk

async def main(league_id, espn_s2, swid):
    c = espn_sdk.Client.new(league_id)
    c.with_cookies(espn_s2, swid)

    league = json.loads(await c.league_body(2025))
    standings = json.loads(await c.standings_body(2025))

    week = json.loads(await c.scoreboard_body(2025, 13))
    matchup = json.loads(await c.matchup_body(2025, 13))
    live = json.loads(await c.current_scoreboard_body(2025))

    page = json.loads(await c.free_agents_body(2025, 13, 0))
    card = json.loads(await c.player_card_body(2025, 3139477, 13))

    moves = json.loads(await c.transactions_body(2025, 1, 4, 2))
    pending = json.loads(await c.pending_transactions_body(2025))

    activity = json.loads(await c.activity_body(2025))
    index = json.loads(await c.communication_index_body(2025))

    seasons = json.loads(await c.history_standings_body())

    public = espn_sdk.Client.public()
    games = json.loads(await public.nfl_scoreboard_body(20251130, 20251201))
    game = json.loads(await public.game_body())
    state = json.loads(await public.game_state_body(2025))
    active = json.loads(await public.players_wl_body(2025))
```

`espn_sdk.pyi` lists every method with its arguments. [coverage.md](coverage.md) maps each method to the ESPN view behind it.

## The current week

`current_week` returns the season and week ESPN is in now. It needs no league:

```python
now = await c.models().current_week()
games = await c.models().scoreboard(now["season"], now["scoring_period"])
```

## Choosing players

`players`, `free_agents`, and `projections`, and their `*_body` reads, take optional filters:

```python
backs = await c.models().free_agents(2025, 13, positions=["RB"], sort="week_projection", limit=10)
page = json.loads(await c.players_body(2025, 13, 0, nfl_teams=["KC"], limit=25))
```

| Option | Picks |
|---|---|
| `positions` | Lineup slots, such as `"RB"`, `"D/ST"`, or `"FLEX"` (every RB, WR, and TE). |
| `nfl_teams` | NFL teams, such as `"KC"`. |
| `ids` | ESPN player ids. |
| `name` | Part of a full name, in any letter case. |
| `sort` | `"owned"` (the default), `"started"`, `"trending"`, `"season_points"`, `"week_points"`, or `"week_projection"`. Highest first. |
| `limit` | At most this many players. For a `*_body` read this is the page size. The default page is 500. |

ESPN applies the filter, so a filtered read is also a much smaller download.

Without a league, `players`, `projections`, and `player_card` work on `Client.public()`. `free_agents` needs a league, because that is where players are free or taken.

## Errors

Every failure is an `espn_sdk.EspnError`, with a subclass for each case worth handling on its own:

```python
try:
    body = await c.league_body(2025)
except espn_sdk.LeagueNotVisibleError:
    print("the cookies expired, or that account is not in the league")
except espn_sdk.RateLimitError as e:
    print("slow down", e.retry_after)
except espn_sdk.DecodeError as e:
    print("ESPN changed", e.field)
except espn_sdk.EspnError as e:
    print(e.code, e.status, e)
```

`EspnError` is a `RuntimeError`, so code written for earlier versions still works. [errors.md](errors.md) lists every code and class.

## Retries and proxies

Brief failures are retried up to twice. `c.with_max_retries(0)` turns that off. `c.with_proxy("http://host:8080")` sends every request through a proxy. [errors.md](errors.md) has the details.
