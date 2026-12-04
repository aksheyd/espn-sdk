#!/usr/bin/env python3
import argparse
import json
import re
import sys
from pathlib import Path

CONFIG_PATH = Path(__file__).resolve().parent.parent / "crates/espn_sdk/tests/scrub.json"
CONFIG = json.loads(CONFIG_PATH.read_text(encoding="utf-8"))
FAKE_LEAGUE_ID = CONFIG["fake_league_id"]
LEAGUE_NAME = CONFIG["league_name"]
LOGO = CONFIG["logo"]
MESSAGE = CONFIG["message"]
AUTHOR = CONFIG["author"]
FAKE_GUID_PREFIX = CONFIG["fake_guid_prefix"]
LEAGUE_ID_TEXT = re.compile(r"leagueIds?[^A-Za-z&}]*")
LEAGUE_ID_KEYS = {"leagueId", "leagueIds"}
HEX = set("0123456789abcdefABCDEF")
TRIM_KEYS = {
    "schedule",
    "teams",
    "members",
    "players",
    "topics",
    "messages",
    "entries",
    "picks",
    "pendingTransactions",
    "transactions",
    "stats",
}
TEXT_KEYS = {"content", "message", "title", "text", "body"}
MEMBER_NAME_KEYS = ("displayName", "firstName", "lastName")
DROP_KEYS = {"notificationSettings"}


def guid_core(value):
    core = value[1:-1] if value.startswith("{") and value.endswith("}") else value
    if len(core) != 36:
        return None
    for i, ch in enumerate(core):
        if i in (8, 13, 18, 23):
            if ch != "-":
                return None
        elif ch not in HEX:
            return None
    return core.upper()


def fake_league_ids(value):
    if isinstance(value, list):
        return [fake_league_ids(v) for v in value]
    if isinstance(value, bool) or value is None:
        return value
    if isinstance(value, int):
        return FAKE_LEAGUE_ID
    if isinstance(value, str):
        return re.sub(r"\d+", str(FAKE_LEAGUE_ID), value)
    return value


class Scrubber:
    def __init__(self, trim, drop=()):
        self.trim = trim
        self.drop = DROP_KEYS | set(drop)
        self.guids = {}
        self.league_ids = set()

    def fake_guid(self, value):
        core = guid_core(value)
        if core is None:
            return None
        if core not in self.guids:
            self.guids[core] = len(self.guids) + 1
        fake = f"{FAKE_GUID_PREFIX}{self.guids[core]:012d}"
        return "{" + fake + "}" if value.startswith("{") else fake

    def member_number(self, member, index):
        ident = member.get("id")
        if isinstance(ident, str) and guid_core(ident):
            self.fake_guid(ident)
            return self.guids[guid_core(ident)]
        return index + 1

    def prepass(self, root):
        bodies = root if isinstance(root, list) else [root]
        for body in bodies:
            if not isinstance(body, dict):
                continue
            if "seasonId" in body and isinstance(body.get("id"), int):
                self.league_ids.add(body["id"])
            for i, member in enumerate(body.get("members") or []):
                if isinstance(member, dict):
                    self.member_number(member, i)

    def run(self, root):
        self.prepass(root)
        if isinstance(root, list):
            root = self.trimmed(root)
            return [self.body(item) for item in root]
        return self.body(root)

    def trimmed(self, items):
        return items[: self.trim] if self.trim is not None else items

    def body(self, body):
        if not isinstance(body, dict):
            return self.walk(body, None)
        out = self.walk(body, None)
        if "seasonId" in out and isinstance(out.get("id"), int):
            out["id"] = FAKE_LEAGUE_ID
        settings = out.get("settings")
        if isinstance(settings, dict) and isinstance(settings.get("name"), str):
            settings["name"] = LEAGUE_NAME
        return out

    def walk(self, value, key, context=None):
        if isinstance(value, dict):
            return self.obj(value, context)
        if isinstance(value, list):
            items = self.trimmed(value) if key in TRIM_KEYS else value
            child = context
            if key == "members":
                child = "member"
            elif key == "teams":
                child = "team"
            elif key in ("topics", "messages") or context == "topic":
                child = "topic"
            elif key == "divisions":
                child = "division"
            return [self.walk(item, None, child) for item in items]
        if isinstance(value, str):
            fake = self.fake_guid(value)
            if fake is not None:
                return fake
            value = LEAGUE_ID_TEXT.sub(
                lambda m: re.sub(r"\d+", str(FAKE_LEAGUE_ID), m.group(0)), value
            )
            for league_id in map(str, self.league_ids):
                if value == league_id or ("://" in value and league_id in value):
                    value = value.replace(league_id, str(FAKE_LEAGUE_ID))
            return value
        if isinstance(value, int) and not isinstance(value, bool) and value in self.league_ids:
            return FAKE_LEAGUE_ID
        return value

    def obj(self, value, context):
        out = {}
        for key, item in value.items():
            if key in self.drop:
                continue
            if key == "clientAddress":
                out[key] = None
                continue
            if key in LEAGUE_ID_KEYS:
                out[key] = fake_league_ids(item)
                continue
            inner = "topic" if context == "topic" or key == "topicsByType" else None
            out[key] = self.walk(item, key, inner)
        if context == "member":
            self.member(out)
        elif context == "team":
            self.team(out)
        elif context == "topic":
            self.topic(out)
        elif context == "division" and isinstance(out.get("name"), str):
            out["name"] = f"{CONFIG['division_prefix']}{out.get('id', 0)}"
        return out

    def member(self, out):
        ident = out.get("id")
        number = None
        if isinstance(ident, str) and guid_core(ident):
            number = int(guid_core(ident)[-12:])
        for key in MEMBER_NAME_KEYS:
            if isinstance(out.get(key), str):
                out[key] = f"{CONFIG['member_prefix']}{number if number is not None else 0}"

    def team(self, out):
        n = out.get("id")
        if not isinstance(n, int):
            return
        if "name" in out:
            out["name"] = f"{CONFIG['team_name_prefix']}{n}"
        if "abbrev" in out:
            out["abbrev"] = f"{CONFIG['team_abbrev_prefix']}{n}"
        if "location" in out:
            out["location"] = CONFIG["team_location"]
        if "nickname" in out:
            out["nickname"] = str(n)
        if "logo" in out:
            out["logo"] = LOGO

    def topic(self, out):
        for key in TEXT_KEYS:
            if isinstance(out.get(key), str):
                out[key] = MESSAGE
        author = out.get("author")
        if isinstance(author, str) and guid_core(author) is None:
            out["author"] = AUTHOR
        elif isinstance(author, dict):
            for key in MEMBER_NAME_KEYS:
                if isinstance(author.get(key), str):
                    author[key] = AUTHOR


def keep_keys(data, keep):
    if isinstance(data, list):
        return [keep_keys(item, keep) for item in data]
    if isinstance(data, dict):
        return {k: v for k, v in data.items() if k in keep}
    return data


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("input")
    parser.add_argument("output")
    parser.add_argument("--trim", type=int, default=None)
    parser.add_argument("--keep", default=None)
    parser.add_argument("--drop", default="")
    args = parser.parse_args()
    with open(args.input, encoding="utf-8") as f:
        data = json.load(f)
    if args.keep:
        keep = args.keep.split(",")
        data = keep_keys(data, keep)
    drop = [k for k in args.drop.split(",") if k]
    out = Scrubber(args.trim, drop).run(data)
    text = json.dumps(out, indent=2, ensure_ascii=False) + "\n"
    if args.output == "-":
        sys.stdout.write(text)
    else:
        with open(args.output, "w", encoding="utf-8") as f:
            f.write(text)


if __name__ == "__main__":
    main()
