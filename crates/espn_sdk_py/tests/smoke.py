import ast
import asyncio
import json
import os
import pathlib
import typing

import espn_sdk

PROXY = os.environ["ESPN_TEST_PROXY"]


PACKAGE = pathlib.Path(__file__).parent.parent / "python/espn_sdk"
CLASSES = {
    node.name: node
    for name in ("types.py", "_native.pyi")
    for node in ast.parse((PACKAGE / name).read_text()).body
    if isinstance(node, ast.ClassDef)
}
SCALARS = {"int": int, "str": str, "bool": bool, "float": (int, float)}


def matches(value, kind, where):
    """Fail unless `value` has exactly the shape the stub gives it."""
    if isinstance(kind, ast.Subscript):
        outer = kind.slice
        if kind.value.id == "Optional":
            if value is not None:
                matches(value, outer, where)
        elif kind.value.id == "List":
            assert isinstance(value, list), where
            for i, item in enumerate(value):
                matches(item, outer, f"{where}[{i}]")
        else:
            assert isinstance(value, dict), where
            for key, item in value.items():
                matches(item, outer.elts[1], f"{where}[{key}]")
    elif kind.id in SCALARS:
        assert isinstance(value, SCALARS[kind.id]), f"{where}: {value!r}"
        assert kind.id == "bool" or not isinstance(value, bool), where
    else:
        fields = {f.target.id: f.annotation for f in CLASSES[kind.id].body}
        assert set(value) == set(fields), f"{where}: {set(value) ^ set(fields)}"
        for name, annotation in fields.items():
            matches(value[name], annotation, f"{where}.{name}")


def check_names():
    for name, node in CLASSES.items():
        exported = getattr(espn_sdk, name)
        assert name in espn_sdk.__all__, name
        if name in ("Client", "Models"):
            for method in node.body:
                stub = " ".join(ast.get_docstring(method).split())
                assert " ".join(getattr(exported, method.name).__doc__.split()) == stub, method.name
    assert "PlayerSort" in espn_sdk.__all__
    assert set(typing.get_type_hints(espn_sdk.Player)) >= {"id", "stats"}


async def check_models():
    c = client(123456)
    models = c.models()
    results = {}
    for method in CLASSES["Models"].body:
        required = len(method.args.args) - len(method.args.defaults)
        names = [arg.arg for arg in method.args.args[1:required]]
        values = {"season": 2025, "scoring_period": 1, "player_id": 3139477, "start": 1, "end": 1}
        if method.name == "nfl_scoreboard":
            values.update(start=20251130, end=20251201)
        result = await getattr(models, method.name)(*(values[name] for name in names))
        assert result, method.name
        matches(result, method.returns, method.name)
        results[method.name] = result
    assert len(results) == 18
    assert results["current_week"] == {"season": 2026, "scoring_period": 16}
    slots = {row["slot"] for row in results["league"]["roster_slots"]}
    assert "QB" in slots, slots
    assert results["players"][0]["position"] in {"QB", "RB", "WR", "TE", "K", "D/ST"}
    assert "T" in results["nfl_scoreboard"]["games"][0]["start"]

    public = espn_sdk.Client.public()
    late = public.models()
    public.with_proxy(PROXY)
    assert await late.pro_teams(2025)
    public.with_scoring("standard")
    assert await late.players(2025, 1)
    assert (await raised(late.free_agents(2025, 1)))[1] == "MISSING_LEAGUE_ID"
    assert rejected(public.with_scoring, "half") == "INVALID_SCORING"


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

    assert await raised(client(1).models().teams(2025)) == (
        espn_sdk.DecodeError, "DECODE", None, None, "teams[0].record")
    check_names()
    await check_models()

    offline = espn_sdk.Client.public()
    offline.with_proxy("http://127.0.0.1:1")
    offline.with_max_retries(0)
    assert await raised(offline.pro_teams_body(2025)) == (
        espn_sdk.NetworkError, "CONNECT", None, None, None)
    assert await raised(espn_sdk.Client.public().league_body(2025)) == (
        espn_sdk.InputError, "MISSING_LEAGUE_ID", None, None, None)

    names = espn_sdk.Client.stat_names()
    assert (names["99"], names["3"], len(names)) == ("def_sack", "pass_yd", 235)

    c = client(123456)
    assert json.loads(await c.transactions_body(2025, 1, 1, 1, types=["WAIVER"]))
    assert json.loads(await c.activity_body(2025, limit=5))
    assert await c.models().recent_activity(2025, limit=5)
    wanted = dict(positions=["RB"], nfl_teams=["KC"], ids=[1], name="a", sort="owned", limit=2)
    for read in (c.players_body, c.free_agents_body, c.projections_body):
        assert json.loads(await read(2025, 1, 0, **wanted))
    for read in (c.models().players, c.models().free_agents, c.models().projections):
        assert isinstance(await read(2025, 1, **wanted), list)
    for read in (
        c.players_body(2025, 1, 0, positions=["NOPE"]),
        c.models().players(2025, 1, sort="NOPE"),
        c.models().free_agents(2025, 1, limit=0),
    ):
        assert (await raised(read))[1] == "INVALID_PLAYER_FILTER"
    for read in (
        c.transactions_body(2025, 1, 1, 1, types=["NOPE"]),
        c.models().transactions(2025, 1, 1, types=["NOPE"]),
    ):
        assert (await raised(read))[1] == "INVALID_TRANSACTION_TYPE"

    assert rejected(offline.with_proxy, "nope") == "INVALID_PROXY"
    assert rejected(offline.with_cookies, "a;b", "c") == "INVALID_COOKIES"


asyncio.run(main())
print("python smoke ok")
