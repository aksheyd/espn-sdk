import asyncio
import json
import os

import espn_sdk

PROXY = os.environ["ESPN_TEST_PROXY"]


def client(league_id, cookies=False):
    c = espn_sdk.Client.new(league_id)
    c.with_proxy(PROXY)
    if cookies:
        c.with_cookies("s2", "{id}")
    return c


async def raised(read):
    try:
        await read
    except espn_sdk.EspnError as e:
        assert isinstance(e, RuntimeError)
        return type(e), e.code, e.status, e.retry_after, e.field
    raise AssertionError("read did not fail")


def rejected(call, *args):
    try:
        call(*args)
    except espn_sdk.InputError as e:
        return e.code
    raise AssertionError("call did not fail")


async def main():
    body = json.loads(await client(123456).league_body(2025))
    assert body["id"] == 123456

    assert await raised(client(401).league_body(2025)) == (
        espn_sdk.AuthError, "UNAUTHORIZED", 401, None, None)
    assert await raised(client(401, cookies=True).league_body(2025)) == (
        espn_sdk.LeagueNotVisibleError, "LEAGUE_NOT_VISIBLE", 401, None, None)
    assert issubclass(espn_sdk.LeagueNotVisibleError, espn_sdk.AuthError)
    assert await raised(client(404).league_body(2025)) == (
        espn_sdk.NotFoundError, "NOT_FOUND", 404, None, None)
    assert await raised(client(429).league_body(2025)) == (
        espn_sdk.RateLimitError, "RATE_LIMITED", 429, 3600.0, None)
    assert await raised(client(1).league_body(2025)) == (
        espn_sdk.DecodeError, "DECODE", None, None, "teams[0].record")

    offline = espn_sdk.Client.public()
    offline.with_proxy("http://127.0.0.1:1")
    offline.with_max_retries(0)
    assert await raised(offline.pro_teams_body(2025)) == (
        espn_sdk.NetworkError, "CONNECT", None, None, None)
    assert await raised(espn_sdk.Client.public().league_body(2025)) == (
        espn_sdk.InputError, "MISSING_LEAGUE_ID", None, None, None)

    assert rejected(offline.with_proxy, "nope") == "INVALID_PROXY"
    assert rejected(offline.with_cookies, "a;b", "c") == "INVALID_COOKIES"


asyncio.run(main())
print("python smoke ok")
