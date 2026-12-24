# Coverage

This table lists every view ESPN's own web client requested while browsing a logged-in league, in one recorded read-only session. 22 views carry data. Each of them has a typed passthrough read in this SDK. Three more views are UI state or personal data and are excluded.

Hosts:

- reads: `lm-api-reads.fantasy.espn.com`
- communication: `lm-api-communication.fantasy.espn.com`

League paths are `seasons/{season}/segments/0/leagues/{league_id}` for 2018 and later, and `leagueHistory/{league_id}?seasonId=` before 2018. A 401 on one path retries the other once.

"Typed" names the keys the view adds that have typed fields. Other keys decode into `extras` and never fail the read.

## Views seen in the capture

| View | Host | SDK read (Rust / Python / TypeScript) | Typed keys the view adds |
|---|---|---|---|
| `mSettings` | reads | `league_body` / `league_body` / `leagueBody` | `settings` |
| `mStatus` | reads | `league_body` / `league_body` / `leagueBody` | `status` |
| `mTeam` | reads | `teams_body` / `teams_body` / `teamsBody` | `teams`, `members` |
| `mRoster` | reads | `roster_body` / `roster_body` / `rosterBody` | `teams[].roster` |
| `mMatchupScore` | reads | `scoreboard_body` / `scoreboard_body` / `scoreboardBody` | `schedule` |
| `mBoxscore` | reads | `boxscore_body` / `boxscore_body` / `boxscoreBody` | `schedule[].home/away.rosterForCurrentScoringPeriod` |
| `mDraftDetail` | reads | `draft_body` / `draft_body` / `draftBody` | `draftDetail` |
| `kona_player_info` | reads | `players_body`, `free_agents_body`, `projections_body` (same in Python; camelCase in TypeScript) | `players` |
| `proTeamSchedules_wl` | reads | `pro_teams_body`, `pro_schedule_body` / same / `proTeamsBody`, `proScheduleBody` | `settings.proTeams` |
| `kona_league_communication` | communication | `activity_body` / `activity_body` / `activityBody` | `topics`, messages with `targetId`, `for`, `from`, `to` |
| `kona_league_messageboard` | communication | `message_board_body` / `message_board_body` / `messageBoardBody` | `topics`, `topicsByType` |
| `kona_communication_league_index` | communication | `communication_index_body` / `communication_index_body` / `communicationIndexBody` | `topics`, `topicsByType` |
| `mMatchup` | reads | `matchup_body` / `matchup_body` / `matchupBody` | `schedule[].home/away.gamesPlayed`, `rosterForMatchupPeriod`, `rosterForMatchupPeriodDelayed` |
| `mScoreboard` | reads | `current_scoreboard_body` / `current_scoreboard_body` / `currentScoreboardBody` | `cumulativeScoreLive`, `totalProjectedPoints`, `winProbability` |
| `mStandings` | reads | `standings_body` / `standings_body` / `standingsBody`; mapped `standings` | `teams[].currentSimulationResults`, `teams[].playoffClinchType`, `status.requestedMatchupPeriodId` |
| `mLiveScoring` | reads | `live_scoring_body` / `live_scoring_body` / `liveScoringBody` | none distinct; see note |
| `mPendingTransactions` | reads | `pending_transactions_body` / `pending_transactions_body` / `pendingTransactionsBody` | `pendingTransactions` |
| `mPositionalRatings` | reads | `positional_ratings_body` / `positional_ratings_body` / `positionalRatingsBody` | `positionAgainstOpponent.positionalRatings` |
| `mTopPerformers` | reads | `top_performers_body` / `top_performers_body` / `topPerformersBody` | none distinct; see note |
| `kona_history_standings` | reads, `leagueHistory/{league_id}` | `history_standings_body` / `history_standings_body` / `historyStandingsBody` | array of seasons: `settings`, `status`, `teams[].record` |
| `kona_game_state` | reads, `seasons/{season}` | `game_state_body` / `game_state_body` / `gameStateBody` | `currentScoringPeriod`, `settings` |
| `players_wl` | reads, `seasons/{season}/players` | `players_wl_body` / `players_wl_body` / `playersWlBody` | top-level array of players |

`mLiveScoring` and `mTopPerformers` added no keys in the capture that other views in the same request did not also return. The SDK sends each view on its own. Their bodies decode as a league body, and any key they add later lands in `extras`.

`kona_game_state`, `players_wl`, and `proTeamSchedules_wl` need no league and no cookies. Without a league, `kona_player_info` and `kona_playercard` read `seasons/{season}/segments/0/leaguedefaults/{id}`, ESPN's default leagues: 3 is PPR and 1 is standard.

## Supported, not seen in the capture

| View | Host | SDK read |
|---|---|---|
| `kona_playercard` | reads | `player_card_body` / `player_card_body` / `playerCardBody` |
| `mTransactions2` | reads | `transactions_body` / `transactions_body` / `transactionsBody` |

`game_body` / `game_body` / `gameBody` reads `games/ffl` with no view: the current season and week. `current_week` is its mapped form.

The NFL games window on `site.api.espn.com` is also supported as `nfl_scoreboard_body`. It is not a fantasy view. ESPN returns at most 100 games for one window and often fails with HTTP 504 past about a week, so keep a `nfl_scoreboard_body` window that short. The mapped `nfl_scoreboard` splits a longer window for you, up to 366 days.

## Excluded

| View | Why |
|---|---|
| `mNav` | Navigation state for the web UI. |
| `modular` | Page layout for the web UI. |
| `chat_unreads` | The signed-in member's unread chat counts, from `communication/lastReadByMember`. It is personal state, not league data. |
