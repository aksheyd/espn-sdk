# League access

A public league can be read without cookies. A private league needs three values from a browser session that can open that league.

## League id

Open the league on `fantasy.espn.com`. The URL contains `leagueId=`. That number is the league id.

## Cookies

1. Sign in to ESPN in the browser.
2. Open the league.
3. Open the browser's developer tools.
4. Open Application, then Cookies, then `https://fantasy.espn.com`.
5. Copy `espn_s2` and `SWID`.

`SWID` includes the curly braces.

## Use

Pass the values to the client. Do not commit them. Do not print them.

```rust
let client = Client::new(league_id)?.with_cookies(&espn_s2, &swid)?;
```

The examples and the playground read the same values from the environment when you choose to set them:

- `ESPN_LEAGUE_ID`
- `ESPN_SEASON`, default `2026`
- `ESPN_S2`
- `ESPN_SWID`

`.env` is gitignored. The library itself never reads these variables.
