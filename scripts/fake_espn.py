"""Run a command against a fake ESPN.

usage: fake_espn.py <command> [args...]

Starts a local HTTPS proxy that answers for ESPN's hosts from the committed
fixtures, then runs the command with ESPN_TEST_PROXY and SSL_CERT_FILE set.
The league id picks the answer: 401, 404, and 429 return that status, 1 returns
a changed field, and 123456 returns fixtures.
"""

import http.server
import json
import os
import pathlib
import ssl
import subprocess
import sys
import tempfile
import threading
import urllib.parse

FIXTURES = pathlib.Path(__file__).parent.parent / "crates/espn_sdk/tests/fixtures"
HOSTS = [
    "lm-api-reads.fantasy.espn.com",
    "lm-api-communication.fantasy.espn.com",
    "site.api.espn.com",
]
VIEWS = {
    "mSettings": "league_settings.json",
    "mTeam": "teams.json",
    "mStandings": "standings.json",
    "mRoster": "roster.json",
    "mBoxscore": "boxscore.json",
    "mMatchupScore": "matchup_score.json",
    "mDraftDetail": "draft.json",
    "kona_player_info": "kona_players.json",
    "kona_playercard": "player_card.json",
    "mTransactions2": "transactions.json",
    "kona_league_communication": "communication_topics.json",
    "kona_league_messageboard": "message_board.json",
    "proTeamSchedules_wl": "pro_teams.json",
}
CHANGED = json.dumps({"id": 1, "teams": [{"id": 1, "record": "changed"}]})


def make_certs(folder):
    def openssl(*args):
        subprocess.run(["openssl", *args], cwd=folder, check=True, capture_output=True)

    names = ",".join(f"DNS:{host}" for host in HOSTS)
    (folder / "leaf.ext").write_text(
        f"subjectAltName={names}\nbasicConstraints=critical,CA:FALSE\nextendedKeyUsage=serverAuth\n"
    )
    openssl("req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "2", "-subj", "/CN=fake-espn-ca",
            "-addext", "basicConstraints=critical,CA:TRUE", "-keyout", "ca.key", "-out", "ca.pem")
    openssl("req", "-newkey", "rsa:2048", "-nodes", "-subj", "/CN=fake-espn",
            "-keyout", "leaf.key", "-out", "leaf.csr")
    openssl("x509", "-req", "-in", "leaf.csr", "-CA", "ca.pem", "-CAkey", "ca.key", "-CAcreateserial",
            "-days", "2", "-extfile", "leaf.ext", "-out", "leaf.pem")


def answer(path):
    url = urllib.parse.urlsplit(path)
    if url.path.endswith("/games"):
        return 200, (FIXTURES / "nfl_scoreboard.json").read_text()
    if url.path.endswith("/games/ffl"):
        return 200, (FIXTURES / "game.json").read_text()
    league = url.path.rsplit("/", 1)[-1]
    if league in ("401", "404", "429"):
        return int(league), "{}"
    if league == "1" and "leaguedefaults" not in url.path:
        return 200, CHANGED
    for view in urllib.parse.parse_qs(url.query).get("view", []):
        if view in VIEWS:
            return 200, (FIXTURES / VIEWS[view]).read_text()
    return 500, "{}"


class Proxy(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    context = None

    def do_CONNECT(self):
        self.send_response(200)
        self.end_headers()
        self.connection = self.context.wrap_socket(self.connection, server_side=True)
        self.rfile = self.connection.makefile("rb")
        self.wfile = self.connection.makefile("wb", buffering=0)
        self.close_connection = False

    def do_GET(self):
        status, body = answer(self.path)
        data = body.encode()
        self.send_response(status)
        if status == 429:
            self.send_header("Retry-After", "3600")
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    with tempfile.TemporaryDirectory() as name:
        folder = pathlib.Path(name)
        make_certs(folder)
        Proxy.context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        Proxy.context.load_cert_chain(folder / "leaf.pem", folder / "leaf.key")
        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Proxy)
        server.daemon_threads = True
        threading.Thread(target=server.serve_forever, daemon=True).start()
        env = dict(
            os.environ,
            ESPN_TEST_PROXY=f"http://127.0.0.1:{server.server_port}",
            SSL_CERT_FILE=str(folder / "ca.pem"),
        )
        env.pop("SSL_CERT_DIR", None)
        code = subprocess.run(sys.argv[1:], env=env).returncode
    sys.exit(code)


if __name__ == "__main__":
    main()
