from typing import Dict, List, Literal, Optional, final

from .types import (
    ActivityTopic,
    Boxscore,
    Draft,
    League,
    Matchup,
    MessageTopic,
    NflScoreboard,
    Player,
    PlayerCard,
    PlayerSort,
    ProSchedule,
    ProTeam,
    Projection,
    SeasonWeek,
    Team,
    TeamRoster,
    Transaction,
)

class EspnError(RuntimeError):
    code: str
    status: Optional[int]
    retry_after: Optional[float]
    field: Optional[str]

class AuthError(EspnError): ...
class LeagueNotVisibleError(AuthError): ...
class ForbiddenError(EspnError): ...
class NotFoundError(EspnError): ...
class RateLimitError(EspnError): ...
class NetworkError(EspnError): ...
class DecodeError(EspnError): ...
class InputError(EspnError): ...

@final
class Client:
    @staticmethod
    def new(league_id: int) -> Client:
        """A client for one league."""
    @staticmethod
    def public() -> Client:
        """A client with no league, for NFL data, player stats, and projections."""
    @staticmethod
    def stat_names() -> Dict[str, str]:
        """The name of every ESPN stat id."""
    def with_cookies(self, espn_s2: str, swid: str) -> None:
        """Sign in to a private league with the `espn_s2` and `SWID` cookies from a browser. They stay in memory."""
    def with_proxy(self, url: str) -> None:
        """Send every request through an `http` or `https` proxy."""
    def with_max_retries(self, max_retries: int) -> None:
        """How many times a request is retried after a brief failure. The default is 2, and 0 turns retries off."""
    def with_scoring(self, scoring: Literal["standard", "ppr"]) -> None:
        """Which default scoring a client with no league uses, `ppr` (the default) or `standard`."""
    def models(self) -> Models:
        """Small typed results instead of ESPN's own JSON."""
    async def league_body(self, season: int) -> str:
        """League settings, status, and draft."""
    async def teams_body(self, season: int) -> str:
        """Teams, owners, records, and current rosters."""
    async def roster_body(self, season: int, scoring_period: int) -> str:
        """Every team's roster in one week."""
    async def scoreboard_body(self, season: int, scoring_period: int) -> str:
        """Matchups and scores in one week."""
    async def boxscore_body(self, season: int, scoring_period: int) -> str:
        """Matchups in one week, with each player's points."""
    async def draft_body(self, season: int) -> str:
        """Draft picks and draft settings."""
    async def players_body(self, season: int, scoring_period: int, offset: int, positions: Optional[List[str]] = None, nfl_teams: Optional[List[str]] = None, ids: Optional[List[int]] = None, name: Optional[str] = None, sort: Optional[PlayerSort] = None, limit: Optional[int] = None) -> str:
        """One page of players, starting at `offset`. The page is 500 players unless the filter sets a limit."""
    async def free_agents_body(self, season: int, scoring_period: int, offset: int, positions: Optional[List[str]] = None, nfl_teams: Optional[List[str]] = None, ids: Optional[List[int]] = None, name: Optional[str] = None, sort: Optional[PlayerSort] = None, limit: Optional[int] = None) -> str:
        """One page of players on no team, starting at `offset`."""
    async def projections_body(self, season: int, scoring_period: int, offset: int, positions: Optional[List[str]] = None, nfl_teams: Optional[List[str]] = None, ids: Optional[List[int]] = None, name: Optional[str] = None, sort: Optional[PlayerSort] = None, limit: Optional[int] = None) -> str:
        """One page of players with their projections, starting at `offset`."""
    async def player_card_body(self, season: int, player_id: int, scoring_period: int) -> str:
        """One player with stats for every week of the season."""
    async def transactions_body(self, season: int, start: int, end: int, scoring_period: int, types: Optional[List[str]] = None) -> str:
        """Adds, drops, waivers, and trades in one week. The week must be inside `start` to `end`."""
    async def activity_body(self, season: int, limit: Optional[int] = None) -> str:
        """The league's recent activity feed, newest first."""
    async def message_board_body(self, season: int) -> str:
        """The league's message board."""
    async def pro_teams_body(self, season: int) -> str:
        """NFL teams, with bye weeks and games."""
    async def pro_schedule_body(self, season: int) -> str:
        """The NFL season schedule. The same body as the pro teams read."""
    async def nfl_scoreboard_body(self, start: int, end: int) -> str:
        """NFL games in an inclusive YYYYMMDD window. ESPN often fails on a window longer than about a week."""
    async def matchup_body(self, season: int, matchup_period: int) -> str:
        """Matchups in one matchup period, with rosters."""
    async def history_standings_body(self) -> str:
        """Final standings for every past season of the league."""
    async def current_scoreboard_body(self, season: int) -> str:
        """The current matchups, with live scores, projections, and win chances."""
    async def standings_body(self, season: int) -> str:
        """Standings, with playoff odds."""
    async def live_scoring_body(self, season: int) -> str:
        """ESPN's live scoring view of the league."""
    async def pending_transactions_body(self, season: int) -> str:
        """Waiver claims and trades that are not processed yet."""
    async def positional_ratings_body(self, season: int) -> str:
        """How many points each NFL team gives up to each position."""
    async def top_performers_body(self, season: int) -> str:
        """ESPN's top performers view for the current matchup."""
    async def game_body(self) -> str:
        """ESPN's fantasy football game: the season and week it is in now. Needs no league."""
    async def game_state_body(self, season: int) -> str:
        """ESPN's game settings for a season. Needs no league."""
    async def players_wl_body(self, season: int) -> str:
        """Every active player's name, team, and position, in one short list. Needs no league."""
    async def communication_index_body(self, season: int) -> str:
        """The first page of the message board, notes, and polls."""

@final
class Models:
    async def current_week(self) -> SeasonWeek:
        """The season and week ESPN is in now. Needs no league."""
    async def league(self, season: int) -> League:
        """League settings, status, scoring, roster slots, and draft picks."""
    async def teams(self, season: int) -> List[Team]:
        """Teams, owners, records, and current rosters."""
    async def standings(self, season: int) -> List[Team]:
        """Teams in playoff seed order."""
    async def roster_for_week(self, season: int, scoring_period: int) -> List[TeamRoster]:
        """Every team's roster in one week."""
    async def scoreboard(self, season: int, scoring_period: int) -> List[Matchup]:
        """Matchups and scores in one week."""
    async def boxscores(self, season: int, scoring_period: int) -> List[Boxscore]:
        """Matchups in one week, with each player's points and projection."""
    async def draft(self, season: int) -> Draft:
        """Draft picks, with the player for each."""
    async def players(self, season: int, scoring_period: int, positions: Optional[List[str]] = None, nfl_teams: Optional[List[str]] = None, ids: Optional[List[int]] = None, name: Optional[str] = None, sort: Optional[PlayerSort] = None, limit: Optional[int] = None) -> List[Player]:
        """Every player ESPN lists, or those the filter picks. Reads as many pages as it takes."""
    async def free_agents(self, season: int, scoring_period: int, positions: Optional[List[str]] = None, nfl_teams: Optional[List[str]] = None, ids: Optional[List[int]] = None, name: Optional[str] = None, sort: Optional[PlayerSort] = None, limit: Optional[int] = None) -> List[Player]:
        """Players on no team, or those the filter picks. Needs a league."""
    async def projections(self, season: int, scoring_period: int, positions: Optional[List[str]] = None, nfl_teams: Optional[List[str]] = None, ids: Optional[List[int]] = None, name: Optional[str] = None, sort: Optional[PlayerSort] = None, limit: Optional[int] = None) -> List[Projection]:
        """Players with a projection for one week."""
    async def player_card(self, season: int, player_id: int, scoring_period: int) -> PlayerCard:
        """One player with stats for every week of the season."""
    async def transactions(self, season: int, start: int, end: int, types: Optional[List[str]] = None) -> List[Transaction]:
        """Adds, drops, waivers, and trades from week `start` to week `end`."""
    async def recent_activity(self, season: int, limit: Optional[int] = None) -> List[ActivityTopic]:
        """The league's recent activity feed, newest first."""
    async def message_board(self, season: int) -> List[MessageTopic]:
        """The league's message board."""
    async def pro_teams(self, season: int) -> List[ProTeam]:
        """NFL teams and their bye weeks. Needs no league."""
    async def pro_schedule(self, season: int) -> ProSchedule:
        """NFL teams and games for a season. Needs no league."""
    async def nfl_scoreboard(self, start: int, end: int) -> NflScoreboard:
        """NFL games in an inclusive YYYYMMDD window of up to 366 days, with scores and odds. Needs no league."""
