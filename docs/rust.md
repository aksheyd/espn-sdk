# Rust

## Install

```bash
cargo add espn_sdk
cargo add tokio --features macros,rt-multi-thread
```

## Client

A public client reads NFL data, the season game state, and player stats and projections. It needs no league and no cookies. `players`, `projections`, `player_card`, and their `*_body` reads use ESPN's default PPR scoring, or standard scoring after `with_scoring(Scoring::Standard)`, from season 2018 on.

```rust
let client = espn_sdk::Client::public()?;
```

A league client reads one league. A private league also needs `espn_s2` and `SWID`. [league-access.md](league-access.md) shows where to find them. The library never reads the environment. Cookies stay in memory and go only to the two fantasy hosts, `lm-api-reads` and `lm-api-communication`.

```rust
let client = espn_sdk::Client::new(league_id)?.with_cookies(&espn_s2, &swid)?;
```

## Passthrough and mapped reads

Every `*_body` method returns the typed ESPN body for one response:

- Keys the SDK knows have typed fields.
- Keys ESPN adds later land in `extras` and never fail the read.
- A known field that changes type is a decode error.
- A pre-2018 season returns `HistoryBody::Many`, the array ESPN sent. A modern season returns `HistoryBody::One`.
- One kona request is one page. `offset` selects the page.

The methods without `_body` map that body into smaller models. They may unwrap history, join pages, skip a bad sibling row, and pick a point total. Use the body when you need every field ESPN sent. Use the mapped model when you want a short, stable shape.

`Client::text` returns the exact JSON text ESPN sent, after the same type check. Python and Node use it for every `*_body` read:

```rust
let params = espn_sdk::StandingsParams::new(2025);
let json = client.text(|c| async move { c.standings_body(params).await }).await?;
```

Mapped models implement `Serialize`. Positions, slots, teams, and closed enums serialize as names such as `"QB"`, dates as ISO 8601, and the `raw` body is left out. Python and Node get this same shape from `client.models()`.

## Reads

League settings and teams:

```rust
use espn_sdk::{LeagueParams, StandingsParams, TeamsParams};

let league = client.league(LeagueParams::new(2025)).await?;
println!("{} has {} teams", league.name, league.size);
let teams = client.teams(TeamsParams::new(2025)).await?;
let standings = client.standings(StandingsParams::new(2025)).await?;
let raw = client.standings_body(StandingsParams::new(2025)).await?;
```

Matchups and scoring:

```rust
use espn_sdk::{BoxscoreParams, MatchupParams, ScoreboardParams, SeasonParams};

let week = client.scoreboard(ScoreboardParams::new(2025, 13)).await?;
let boxes = client.boxscores(BoxscoreParams::new(2025, 13)).await?;
let matchup = client.matchup_body(MatchupParams::new(2025, 13)).await?;
let live = client.current_scoreboard_body(SeasonParams::new(2025)).await?;
```

Players:

```rust
use espn_sdk::{FreeAgentsParams, PlayerCardParams, PlayersParams};

let available = client.free_agents(FreeAgentsParams::new(2025, 13)).await?;
let page = client.players_body(PlayersParams::new(2025, 13), 0).await?;
let card = client.player_card(PlayerCardParams::new(2025, 3139477, 13)).await?;
let active = client.players_wl_body(espn_sdk::SeasonParams::new(2025)).await?;
```

A `PlayerFilter` narrows `players`, `free_agents`, `projections`, and their `*_body` reads. ESPN applies it, so the download is smaller too:

```rust
use espn_sdk::{FreeAgentsParams, LineupSlot, PlayerFilter, PlayerSort};

let filter = PlayerFilter::new()
    .positions([LineupSlot::RunningBack])
    .sort(PlayerSort::WeekProjection)
    .limit(10);
let backs = client.free_agents(FreeAgentsParams::new(2025, 13).filter(filter)).await?;
```

It can also pick by `nfl_teams`, `ids`, and `name`. For a `*_body` read, `limit` is the page size.

Transactions:

```rust
use espn_sdk::{SeasonParams, TransactionsParams};

let moves = client.transactions(TransactionsParams::new(2025, 1, 4)).await?;
let pending = client.pending_transactions_body(SeasonParams::new(2025)).await?;
```

League communication:

```rust
use espn_sdk::{ActivityParams, MessageBoardParams, SeasonParams};

let activity = client.recent_activity(ActivityParams::new(2025).limit(10)).await?;
let board = client.message_board(MessageBoardParams::new(2025)).await?;
let index = client.communication_index_body(SeasonParams::new(2025)).await?;
```

Public NFL and season data:

```rust
use espn_sdk::{GameStateParams, NflScoreboardParams, ProScheduleParams};

let games = client.nfl_scoreboard(NflScoreboardParams::new(20251130, 20251201)?).await?;
let schedule = client.pro_schedule(ProScheduleParams::new(2025)).await?;
let now = client.current_week().await?;
let state = client.game_state_body(GameStateParams::new(2025)).await?;
```

`current_week` returns the season and week ESPN is in now, ready to pass to a week read: `client.scoreboard(client.current_week().await?)`.

League history:

```rust
let seasons = client.history_standings_body().await?;
let old = client.league_body(espn_sdk::LeagueParams::new(2016)).await?;
```

[coverage.md](coverage.md) lists every read and the ESPN view behind it.

## Errors

Every read returns `Result<_, espn_sdk::Error>`. An error never contains a cookie or the ESPN body.

```rust
use espn_sdk::Error;

match client.league(espn_sdk::LeagueParams::new(2025)).await {
    Ok(league) => println!("{}", league.name),
    Err(Error::LeagueNotVisible) => eprintln!("these cookies cannot see the league"),
    Err(Error::Unauthorized { reason }) => eprintln!("private league: {reason}"),
    Err(Error::NotFound) => eprintln!("no such league or season"),
    Err(Error::RateLimited { retry_after }) => eprintln!("slow down: {retry_after:?}"),
    Err(Error::Decode(e)) => eprintln!("ESPN changed a field: {e}"),
    Err(e) => eprintln!("{e}"),
}
```

`DecodeError::field()` names the ESPN field that changed, such as `teams[0].record`. The message adds the JSON type ESPN sent, never the value.

`MissingLeagueId` means a league read ran on `Client::public()`. `InvalidCookies`, `InvalidDateWindow`, and `InvalidWeekRange` are input errors raised before any request. `PageCap` means a mapped player read stopped at the page limit instead of returning a partial list.

`Error::code()` is a stable name for each failure, shared with Python and Node. [errors.md](errors.md) lists them, and covers retries (`with_max_retries`) and proxies (`with_proxy`).
