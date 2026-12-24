import { Client } from "../index.js";

async function main() {
  const board = await Client.publicClient().models().nflScoreboard(20251130, 20251201);
  console.log(`Node: ${board.games.length} NFL games`);

  const { ESPN_LEAGUE_ID, ESPN_S2, ESPN_SWID, ESPN_SEASON } = process.env;
  if (!ESPN_LEAGUE_ID) {
    console.log("Node: league skipped, ESPN_LEAGUE_ID is not set");
    return;
  }
  const client = Client.new(Number(ESPN_LEAGUE_ID));
  if (ESPN_S2 && ESPN_SWID) client.withCookies(ESPN_S2, ESPN_SWID);
  const teams = await client.models().teams(Number(ESPN_SEASON || 2026));
  console.log(`Node: ${teams.length} league teams`);
  for (const { name, record } of teams) {
    console.log(`  ${name} ${record.wins ?? 0}-${record.losses ?? 0}`);
  }
}

main().catch((e) => {
  console.error(`${e.code ?? "ERROR"}: ${e.message}`);
  process.exitCode = 1;
});
