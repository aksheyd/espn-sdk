# Unofficial ESPN Fantasy Football SDK

Typed reads of ESPN's fantasy football web APIs for Rust, Python, and TypeScript.

Coverage: every data view ESPN's web client uses for a league, 22 of 22, plus `kona_playercard` and `mTransactions2`. The [coverage table](docs/coverage.md) maps each view to its method.

Not affiliated with ESPN. ESPN is a trademark of ESPN, Inc. The API can change without notice.

## Quick start

Rust, `cargo add espn_sdk` and `cargo add tokio --features macros,rt-multi-thread`:

```rust
#[tokio::main]
async fn main() -> Result<(), espn_sdk::Error> {
    let client = espn_sdk::Client::public()?;
    let board = client
        .nfl_scoreboard_body(espn_sdk::NflScoreboardParams::new(20251130, 20251201)?)
        .await?;
    println!("{} games", board.events.len());
    Ok(())
}
```

Python, `pip install espn-sdk`:

```python
import asyncio, json
import espn_sdk

async def main():
    client = espn_sdk.Client.public()
    body = json.loads(await client.nfl_scoreboard_body(20251130, 20251201))
    print(len(body["events"]))

asyncio.run(main())
```

TypeScript, `npm install espn-sdk`, in an ES module:

```typescript
import { Client } from "espn-sdk";

const client = Client.publicClient();
const body = JSON.parse(await client.nflScoreboardBody(20251130, 20251201));
console.log(body.events.length);
```

Those reads return ESPN's own JSON. For smaller, ready-to-use results in Python and TypeScript, opt in with `client.models()`:

```python
client = espn_sdk.Client.new(league_id)
teams = await client.models().teams(2025)
print(teams[0]["name"], teams[0]["record"]["wins"])
```

Player stats and projections need no league. They use ESPN's PPR scoring, or standard with `with_scoring("standard")`:

```python
client = espn_sdk.Client.public()
backs = await client.models().projections(2025, 13, positions=["RB"], sort="week_projection", limit=10)
for back in backs:
    print(back["player"]["full_name"], back["applied_total"])
```

## Docs

- [Rust](docs/rust.md)
- [Python](docs/python.md)
- [TypeScript](docs/typescript.md)
- [Errors, retries, and proxies](docs/errors.md)
- [League access](docs/league-access.md): league id and cookies for a private league

## Develop

You need Rust stable and [just](https://github.com/casey/just).

```bash
just check
```

To try the local build against live ESPN:

- `just latest` switches to `main`, pulls it, and runs `just try`.
- `just try` builds the Rust, Python, and Node SDKs and makes a short live read with each. `just try-rust`, `just try-python`, and `just try-node` run one.
- `just live-check` runs every read.
- `just playground` starts the playground on http://127.0.0.1:8787.

With no setup these read public NFL data. Put `ESPN_LEAGUE_ID`, `ESPN_S2`, and `ESPN_SWID` in `.env` to read your league too.

- `just python` builds the Python module into the active virtualenv. It needs [maturin](https://www.maturin.rs), for example `uv tool install maturin` or `pip install maturin`.
- `just node` builds the Node binary. It needs Node 18 or later and npm.
- `PLAYGROUND_PORT` changes the playground's port. The playground reads `ESPN_LEAGUE_ID`, `ESPN_SEASON`, `ESPN_S2`, and `ESPN_SWID` from `.env`, which is gitignored.
- [RELEASING.md](RELEASING.md) covers releases.

## License

[MIT](LICENSE)
