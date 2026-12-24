import assert from "node:assert/strict";
import { Client } from "../index.js";

function client(leagueId, cookies = false) {
  const c = Client.new(leagueId);
  c.withProxy(process.env.ESPN_TEST_PROXY);
  if (cookies) c.withCookies("s2", "{id}");
  return c;
}

async function rejects(read, code, status = null, retryAfter = null, field = null) {
  await assert.rejects(read, (e) => {
    assert.ok(e instanceof Error);
    assert.ok(e.message.length > 0);
    assert.deepEqual([e.code, e.status, e.retryAfter, e.field], [code, status, retryAfter, field]);
    return true;
  });
}

const body = JSON.parse(await client(123456).leagueBody(2025));
assert.equal(body.id, 123456);

await rejects(client(401).leagueBody(2025), "UNAUTHORIZED", 401);
await rejects(client(401, true).leagueBody(2025), "LEAGUE_NOT_VISIBLE", 401);
await rejects(client(404).leagueBody(2025), "NOT_FOUND", 404);
await rejects(client(429).leagueBody(2025), "RATE_LIMITED", 429, 3600);
await rejects(client(1).leagueBody(2025), "DECODE", null, null, "teams[0].record");

await rejects(client(1).models().teams(2025), "DECODE", null, null, "teams[0].record");

const models = client(123456).models();
const results = {
  league: await models.league(2025),
  teams: await models.teams(2025),
  standings: await models.standings(2025),
  rosterForWeek: await models.rosterForWeek(2025, 1),
  scoreboard: await models.scoreboard(2025, 1),
  boxscores: await models.boxscores(2025, 1),
  draft: await models.draft(2025),
  players: await models.players(2025, 1),
  freeAgents: await models.freeAgents(2025, 1),
  projections: await models.projections(2025, 1),
  playerCard: await models.playerCard(2025, 3139477, 1),
  transactions: await models.transactions(2025, 1, 1),
  recentActivity: await models.recentActivity(2025),
  messageBoard: await models.messageBoard(2025),
  proTeams: await models.proTeams(2025),
  proSchedule: await models.proSchedule(2025),
  nflScoreboard: await models.nflScoreboard(20251130, 20251201),
};

function check(value, where) {
  assert.notEqual(value, undefined, where);
  assert.notEqual(typeof value, "bigint", where);
  if (value === null || typeof value !== "object") return;
  for (const [key, item] of Object.entries(value)) {
    assert.ok(!key.includes("_"), `${where}.${key}`);
    check(item, `${where}.${key}`);
  }
}
for (const [name, result] of Object.entries(results)) check(result, name);

assert.equal(results.league.id, 123456);
assert.ok(results.league.rosterSlots.some((row) => row.slot === "QB"));
assert.equal(typeof results.teams[0].record.pointsFor, "number");
assert.ok(results.players[0].fullName.length > 0);
assert.ok(!Number.isNaN(Date.parse(results.nflScoreboard.games[0].start)));

const c = client(123456);
assert.ok(JSON.parse(await c.transactionsBody(2025, 1, 1, 1, ["WAIVER"])));
assert.ok(JSON.parse(await c.activityBody(2025, 5)));
assert.ok(await c.models().recentActivity(2025, 5));
const filter = { positions: ["RB"], nflTeams: ["KC"], ids: [1], name: "a", sort: "owned", limit: 2 };
assert.ok(JSON.parse(await c.playersBody(2025, 1, 0, filter)));
assert.ok(JSON.parse(await c.freeAgentsBody(2025, 1, 0, { limit: 2 })));
assert.ok(JSON.parse(await c.projectionsBody(2025, 1, 0, {})));
assert.ok(await c.models().players(2025, 1, { limit: 2 }));
assert.ok(await c.models().freeAgents(2025, 1, { limit: 2 }));
assert.ok(await c.models().projections(2025, 1, { limit: 2 }));
await rejects(c.playersBody(2025, 1, 0, { positions: ["NOPE"] }), "INVALID_PLAYER_FILTER");
await rejects(c.models().players(2025, 1, { limit: -1 }), "INVALID_PLAYER_FILTER");
await rejects(c.models().players(2025, 1, { sort: "NOPE" }), "INVALID_PLAYER_FILTER");
await rejects(c.transactionsBody(2025, 1, 1, 1, ["NOPE"]), "INVALID_TRANSACTION_TYPE");
await rejects(c.models().transactions(2025, 1, 1, ["NOPE"]), "INVALID_TRANSACTION_TYPE");

assert.deepEqual(await c.models().currentWeek(), { season: 2026, scoringPeriod: 16 });
assert.equal(Client.statNames()["99"], "def_sack");

const pub = Client.publicClient();
pub.withProxy(process.env.ESPN_TEST_PROXY);
pub.withScoring("standard");
assert.ok((await pub.models().players(2025, 1)).length > 0);
await rejects(pub.freeAgentsBody(2025, 1, 0), "MISSING_LEAGUE_ID");
assert.throws(() => pub.withScoring("half"), { code: "INVALID_SCORING" });

const offline = Client.publicClient();
offline.withProxy("http://127.0.0.1:1");
offline.withMaxRetries(0);
await rejects(offline.proTeamsBody(2025), "CONNECT");
await rejects(Client.publicClient().leagueBody(2025), "MISSING_LEAGUE_ID");

assert.throws(() => offline.withProxy("nope"), { code: "INVALID_PROXY" });
assert.throws(() => offline.withCookies("a;b", "c"), { code: "INVALID_COOKIES" });

console.log("node smoke ok");
