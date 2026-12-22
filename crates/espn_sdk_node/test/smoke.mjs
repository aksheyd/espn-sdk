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

const offline = Client.publicClient();
offline.withProxy("http://127.0.0.1:1");
offline.withMaxRetries(0);
await rejects(offline.proTeamsBody(2025), "CONNECT");
await rejects(Client.publicClient().leagueBody(2025), "MISSING_LEAGUE_ID");

assert.throws(() => offline.withProxy("nope"), { code: "INVALID_PROXY" });
assert.throws(() => offline.withCookies("a;b", "c"), { code: "INVALID_COOKIES" });

console.log("node smoke ok");
