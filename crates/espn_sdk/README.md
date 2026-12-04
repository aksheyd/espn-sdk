# espn_sdk

Unofficial ESPN Fantasy Football SDK for Rust. Reads only. Not affiliated with ESPN. The API can change without notice.

```rust
use espn_sdk::{Client, NflScoreboardParams};

#[tokio::main]
async fn main() -> Result<(), espn_sdk::Error> {
    let client = Client::public()?;
    let board = client
        .nfl_scoreboard_body(NflScoreboardParams::new(20251130, 20251201)?)
        .await?;
    println!("{} games", board.events.len());
    Ok(())
}
```

Every `*_body` method returns the typed ESPN body for one response. Keys ESPN adds later land in `extras`. The other methods map that body into smaller models.

Guide: [docs/rust.md](https://github.com/aksheyd/espn-sdk/blob/main/docs/rust.md). Coverage: [docs/coverage.md](https://github.com/aksheyd/espn-sdk/blob/main/docs/coverage.md). License: MIT.
