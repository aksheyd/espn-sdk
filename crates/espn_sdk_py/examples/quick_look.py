import asyncio
import os
import sys

import espn_sdk


async def main():
    board = await espn_sdk.Client.public().models().nfl_scoreboard(20251130, 20251201)
    print(f"Python: {len(board['games'])} NFL games")

    league_id = os.environ.get("ESPN_LEAGUE_ID")
    if not league_id:
        print("Python: league skipped, ESPN_LEAGUE_ID is not set")
        return
    client = espn_sdk.Client.new(int(league_id))
    espn_s2, swid = os.environ.get("ESPN_S2"), os.environ.get("ESPN_SWID")
    if espn_s2 and swid:
        client.with_cookies(espn_s2, swid)
    teams = await client.models().teams(int(os.environ.get("ESPN_SEASON") or 2026))
    print(f"Python: {len(teams)} league teams")
    for team in teams:
        record = team["record"]
        print(f"  {team['name']} {record['wins'] or 0}-{record['losses'] or 0}")


try:
    asyncio.run(main())
except espn_sdk.EspnError as e:
    sys.exit(f"{e.code}: {e}")
