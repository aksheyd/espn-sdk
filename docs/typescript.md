# TypeScript and Node

## Install

```bash
npm install espn-sdk
```

One package ships native binaries for Linux x64 and arm64, macOS x64 and arm64, and Windows x64. Node 18 or later. The Linux binaries need glibc 2.17 or later. musl and Alpine are not supported. Types come from the bundled `index.d.ts`.

## Client

```typescript
import { Client } from "espn-sdk";

const pub = Client.publicClient();
const league = Client.new(leagueId);
league.withCookies(espnS2, swid);
```

A public client reads NFL data, the season game state, and player stats and projections. Those players are scored with ESPN's default PPR rules, or standard rules after `pub.withScoring("standard")`, from season 2018 on. A league client reads one league. A private league needs `espn_s2` and `SWID`. [league-access.md](league-access.md) shows where to find them. The library never reads the environment for league ids or cookies. The generated napi-rs loader in `index.js` reads only its own `NAPI_RS_NATIVE_LIBRARY_PATH`, `NAPI_RS_ENFORCE_VERSION_CHECK`, `NAPI_RS_FORCE_WASI`, and `NAPI_RS_WASI_FLAVOR` variables, which choose which binary to load. Cookies stay in memory and go only to ESPN's two fantasy hosts.

## Passthrough by default

Every `*Body` method returns a `Promise<string>` that holds the ESPN body as JSON:

- The string is exactly what ESPN sent. The SDK checks the types of the fields it knows first, and rejects with `DECODE` if one changed.
- A pre-2018 season returns the array ESPN sent. A modern season returns one object.
- One player page per call. `offset` selects the page.

Two reads take an extra option. `activityBody(season, 50)` changes how many topics ESPN returns. `transactionsBody(season, start, end, week, ["WAIVER"])` changes which transaction types it returns. The model reads take the same options. The default is 25 topics, and the types `FREEAGENT`, `WAIVER`, `WAIVER_ERROR`, and `TRADE_ACCEPT`.

## Simple models, when you ask for them

`client.models()` gives a second set of reads that return small typed objects instead of the ESPN body:

```typescript
import type { League, Team } from "espn-sdk";

const models = c.models();

const league: League = await models.league(2025);
console.log(league.name, league.size);

const teams: Team[] = await models.teams(2025);
for (const team of teams) console.log(team.name, team.record.wins, team.record.losses);

for (const player of await models.freeAgents(2025, 13)) {
  console.log(player.fullName, player.position, player.nflTeam);
}
```

- Every key in the type is always present. A value ESPN did not send is `null`.
- Positions, lineup slots, NFL teams, and stats are names such as `"QB"` and `"KC"`. Keys of `stats` and `appliedStats` are ESPN stat ids.
- Dates are ISO 8601 strings in UTC.
- One call can make several requests. `players`, `freeAgents`, and `projections` join every page. `transactions(season, start, end)` reads each week in the range. A row ESPN sent broken can be skipped.
- Fields the model leaves out are only in the body. Use the `*Body` read for those.
- Cookies, proxy, and retry settings are shared with the client.

`stats` is keyed by ESPN stat id, here and in the raw body. `Client.statNames()` turns ids into names:

```typescript
const names = Client.statNames();
const named = Object.fromEntries(Object.entries(line.stats).map(([id, value]) => [names[id] ?? id, value]));
```

## Reads

```typescript
import { Client } from "espn-sdk";

const c = Client.new(leagueId);
c.withCookies(espnS2, swid);

const league = JSON.parse(await c.leagueBody(2025));
const standings = JSON.parse(await c.standingsBody(2025));

const week = JSON.parse(await c.scoreboardBody(2025, 13));
const matchup = JSON.parse(await c.matchupBody(2025, 13));
const live = JSON.parse(await c.currentScoreboardBody(2025));

const page = JSON.parse(await c.freeAgentsBody(2025, 13, 0));
const card = JSON.parse(await c.playerCardBody(2025, 3139477, 13));

const moves = JSON.parse(await c.transactionsBody(2025, 1, 4, 2));
const pending = JSON.parse(await c.pendingTransactionsBody(2025));

const activity = JSON.parse(await c.activityBody(2025));
const index = JSON.parse(await c.communicationIndexBody(2025));

const seasons = JSON.parse(await c.historyStandingsBody());

const pub = Client.publicClient();
const games = JSON.parse(await pub.nflScoreboardBody(20251130, 20251201));
const game = JSON.parse(await pub.gameBody());
const state = JSON.parse(await pub.gameStateBody(2025));
const active = JSON.parse(await pub.playersWlBody(2025));
```

[coverage.md](coverage.md) maps each method to the ESPN view behind it.

## The current week

`currentWeek` returns the season and week ESPN is in now. It needs no league:

```typescript
const now = await client.models().currentWeek();
const games = await client.models().scoreboard(now.season, now.scoringPeriod);
```

## Choosing players

`players`, `freeAgents`, and `projections`, and their `*Body` reads, take an optional filter last:

```typescript
const backs = await client.models().freeAgents(2025, 13, { positions: ["RB"], sort: "week_projection", limit: 10 });
const page = JSON.parse(await client.playersBody(2025, 13, 0, { nflTeams: ["KC"], limit: 25 }));
```

| Option | Picks |
|---|---|
| `positions` | Lineup slots, such as `"RB"`, `"D/ST"`, or `"FLEX"` (every RB, WR, and TE). |
| `nflTeams` | NFL teams, such as `"KC"`. |
| `ids` | ESPN player ids. |
| `name` | Part of a full name, in any letter case. |
| `sort` | `"owned"` (the default), `"started"`, `"trending"`, `"season_points"`, `"week_points"`, or `"week_projection"`. Highest first. |
| `limit` | At most this many players. For a `*Body` read this is the page size. The default page is 500. |

ESPN applies the filter, so a filtered read is also a much smaller download.

Without a league, `players`, `projections`, and `playerCard` work on `Client.publicClient()`. `freeAgents` needs a league, because that is where players are free or taken.

## Errors

A failed read rejects with an `Error` that carries a `code`. The `EspnError` and `EspnErrorCode` types describe it:

```typescript
import type { EspnError } from "espn-sdk";

try {
  await c.leagueBody(2025);
} catch (e) {
  const err = e as EspnError;
  switch (err.code) {
    case "LEAGUE_NOT_VISIBLE": // the cookies expired, or that account is not in the league
    case "RATE_LIMITED":       // err.retryAfter is the wait in seconds, when ESPN sent one
    case "DECODE":             // err.field is the ESPN field that changed
    default:
      console.error(err.code, err.status, err.message);
  }
}
```

[errors.md](errors.md) lists every code.

## Retries and proxies

Brief failures are retried up to twice. `c.withMaxRetries(0)` turns that off. `c.withProxy("http://host:8080")` sends every request through a proxy. [errors.md](errors.md) has the details.
