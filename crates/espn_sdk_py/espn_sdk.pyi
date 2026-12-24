from typing import Dict, List, Literal, Optional, TypedDict

PlayerSort = Literal["owned", "started", "trending", "season_points", "week_points", "week_projection"]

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

class Client:
    @staticmethod
    def new(league_id: int) -> Client: ...
    @staticmethod
    def public() -> Client: ...
    @staticmethod
    def stat_names() -> Dict[str, str]: ...
    def with_cookies(self, espn_s2: str, swid: str) -> None: ...
    def with_proxy(self, url: str) -> None: ...
    def with_max_retries(self, max_retries: int) -> None: ...
    def with_scoring(self, scoring: Literal["standard", "ppr"]) -> None: ...
    def models(self) -> Models: ...
    async def league_body(self, season: int) -> str: ...
    async def teams_body(self, season: int) -> str: ...
    async def roster_body(self, season: int, scoring_period: int) -> str: ...
    async def scoreboard_body(self, season: int, scoring_period: int) -> str: ...
    async def boxscore_body(self, season: int, scoring_period: int) -> str: ...
    async def draft_body(self, season: int) -> str: ...
    async def players_body(self, season: int, scoring_period: int, offset: int, positions: Optional[List[str]] = None, nfl_teams: Optional[List[str]] = None, ids: Optional[List[int]] = None, name: Optional[str] = None, sort: Optional[PlayerSort] = None, limit: Optional[int] = None) -> str: ...
    async def free_agents_body(self, season: int, scoring_period: int, offset: int, positions: Optional[List[str]] = None, nfl_teams: Optional[List[str]] = None, ids: Optional[List[int]] = None, name: Optional[str] = None, sort: Optional[PlayerSort] = None, limit: Optional[int] = None) -> str: ...
    async def projections_body(self, season: int, scoring_period: int, offset: int, positions: Optional[List[str]] = None, nfl_teams: Optional[List[str]] = None, ids: Optional[List[int]] = None, name: Optional[str] = None, sort: Optional[PlayerSort] = None, limit: Optional[int] = None) -> str: ...
    async def player_card_body(self, season: int, player_id: int, scoring_period: int) -> str: ...
    async def transactions_body(self, season: int, start: int, end: int, scoring_period: int, types: Optional[List[str]] = None) -> str: ...
    async def activity_body(self, season: int, limit: Optional[int] = None) -> str: ...
    async def message_board_body(self, season: int) -> str: ...
    async def pro_teams_body(self, season: int) -> str: ...
    async def pro_schedule_body(self, season: int) -> str: ...
    async def nfl_scoreboard_body(self, start: int, end: int) -> str: ...
    async def matchup_body(self, season: int, matchup_period: int) -> str: ...
    async def history_standings_body(self) -> str: ...
    async def current_scoreboard_body(self, season: int) -> str: ...
    async def standings_body(self, season: int) -> str: ...
    async def live_scoring_body(self, season: int) -> str: ...
    async def pending_transactions_body(self, season: int) -> str: ...
    async def positional_ratings_body(self, season: int) -> str: ...
    async def top_performers_body(self, season: int) -> str: ...
    async def game_body(self) -> str: ...
    async def game_state_body(self, season: int) -> str: ...
    async def players_wl_body(self, season: int) -> str: ...
    async def communication_index_body(self, season: int) -> str: ...

class Models:
    async def current_week(self) -> SeasonWeek: ...
    async def league(self, season: int) -> League: ...
    async def teams(self, season: int) -> List[Team]: ...
    async def standings(self, season: int) -> List[Team]: ...
    async def roster_for_week(self, season: int, scoring_period: int) -> List[TeamRoster]: ...
    async def scoreboard(self, season: int, scoring_period: int) -> List[Matchup]: ...
    async def boxscores(self, season: int, scoring_period: int) -> List[Boxscore]: ...
    async def draft(self, season: int) -> Draft: ...
    async def players(self, season: int, scoring_period: int, positions: Optional[List[str]] = None, nfl_teams: Optional[List[str]] = None, ids: Optional[List[int]] = None, name: Optional[str] = None, sort: Optional[PlayerSort] = None, limit: Optional[int] = None) -> List[Player]: ...
    async def free_agents(self, season: int, scoring_period: int, positions: Optional[List[str]] = None, nfl_teams: Optional[List[str]] = None, ids: Optional[List[int]] = None, name: Optional[str] = None, sort: Optional[PlayerSort] = None, limit: Optional[int] = None) -> List[Player]: ...
    async def projections(self, season: int, scoring_period: int, positions: Optional[List[str]] = None, nfl_teams: Optional[List[str]] = None, ids: Optional[List[int]] = None, name: Optional[str] = None, sort: Optional[PlayerSort] = None, limit: Optional[int] = None) -> List[Projection]: ...
    async def player_card(self, season: int, player_id: int, scoring_period: int) -> PlayerCard: ...
    async def transactions(self, season: int, start: int, end: int, types: Optional[List[str]] = None) -> List[Transaction]: ...
    async def recent_activity(self, season: int, limit: Optional[int] = None) -> List[ActivityTopic]: ...
    async def message_board(self, season: int) -> List[MessageTopic]: ...
    async def pro_teams(self, season: int) -> List[ProTeam]: ...
    async def pro_schedule(self, season: int) -> ProSchedule: ...
    async def nfl_scoreboard(self, start: int, end: int) -> NflScoreboard: ...

# models: begin
class ActivityTopic(TypedDict):
    id: str
    topic_type: Optional[str]
    date: Optional[str]
    author: Optional[str]
    messages: List[ActivityMessage]

class ActivityMessage(TypedDict):
    id: str
    message_type_id: Optional[int]
    action: Optional[str]
    date: Optional[str]
    content: Optional[str]
    target: Optional[ActivityItem]

class ActivityItem(TypedDict):
    player_id: Optional[int]
    from_team_id: Optional[int]
    to_team_id: Optional[int]

class MessageTopic(TypedDict):
    id: str
    topic_type: Optional[str]
    date: Optional[str]
    author: Optional[str]
    content: Optional[str]
    messages: List[ActivityMessage]

class Draft(TypedDict):
    drafted: Optional[bool]
    in_progress: Optional[bool]
    complete_date: Optional[str]
    draft_type: str
    auction_budget: Optional[float]
    pick_order: List[int]
    picks: List[DraftPick]

class DraftPick(TypedDict):
    id: Optional[int]
    overall: Optional[int]
    round: Optional[int]
    round_pick: Optional[int]
    team_id: int
    player_id: int
    player: Optional[Player]
    keeper: Optional[bool]
    bid_amount: Optional[float]
    lineup_slot: Optional[str]

class League(TypedDict):
    id: int
    season: int
    name: str
    size: int
    is_public: Optional[bool]
    scoring_period_id: Optional[int]
    status: LeagueStatus
    scoring_items: List[ScoringItem]
    roster_slots: List[RosterSlotCount]
    schedule: ScheduleSettings
    acquisition: AcquisitionSettings
    trade: TradeSettings
    draft: Draft
    playoff_matchup_periods: Optional[int]

class LeagueStatus(TypedDict):
    current_matchup_period: Optional[int]
    final_scoring_period: int
    first_scoring_period: Optional[int]
    latest_scoring_period: Optional[int]
    is_active: Optional[bool]
    is_expired: Optional[bool]
    teams_joined: Optional[int]
    previous_seasons: List[int]

class ScoringItem(TypedDict):
    stat_id: int
    stat: str
    points: Optional[float]
    points_overrides: Dict[str, float]
    is_reverse_item: Optional[bool]

class RosterSlotCount(TypedDict):
    slot: str
    count: int

class ScheduleSettings(TypedDict):
    matchup_period_count: Optional[int]
    matchup_period_length: Optional[int]
    playoff_matchup_period_length: Optional[int]
    playoff_team_count: Optional[int]
    divisions: List[Division]
    matchup_periods: Dict[str, MatchupPeriod]

class MatchupPeriod(TypedDict):
    id: int
    scoring_periods: List[int]

class Division(TypedDict):
    id: Optional[int]
    name: str
    size: Optional[int]

class AcquisitionSettings(TypedDict):
    acquisition_type: Optional[str]
    is_using_acquisition_budget: Optional[bool]
    acquisition_budget: Optional[float]
    minimum_bid: Optional[float]
    waiver_hours: Optional[int]

class TradeSettings(TypedDict):
    deadline: Optional[str]
    max: Optional[int]
    revision_hours: Optional[int]
    veto_votes_required: Optional[int]

class Matchup(TypedDict):
    id: int
    matchup_period: int
    home: Optional[MatchupSide]
    away: Optional[MatchupSide]
    winner: Optional[str]
    playoff_tier: Optional[str]

class MatchupSide(TypedDict):
    team_id: int
    points: float
    adjustment: Optional[float]

class Boxscore(TypedDict):
    id: int
    matchup_period: int
    home: Optional[BoxscoreSide]
    away: Optional[BoxscoreSide]
    winner: Optional[str]

class BoxscoreSide(TypedDict):
    team_id: int
    points: float
    live: bool
    projected_points: Optional[float]
    players: List[BoxscorePlayer]

class BoxscorePlayer(TypedDict):
    player: Player
    lineup_slot: Optional[str]
    points: Optional[float]
    projected_points: Optional[float]

class NflCompetitor(TypedDict):
    team: Optional[str]
    abbrev: str
    name: str
    home: bool
    score: Optional[float]
    winner: Optional[bool]
    record: Optional[str]

class NflGame(TypedDict):
    id: str
    start: str
    status: str
    summary: Optional[str]
    home: Optional[NflCompetitor]
    away: Optional[NflCompetitor]
    odds: Optional[NflOdds]
    venue: Optional[str]

class NflScoreboard(TypedDict):
    start: int
    end: int
    games: List[NflGame]

class NflOdds(TypedDict):
    spread: float
    over_under: Optional[float]
    home_moneyline: Optional[int]
    away_moneyline: Optional[int]

class Player(TypedDict):
    id: int
    first_name: str
    last_name: str
    full_name: str
    position: Optional[str]
    nfl_team: Optional[str]
    eligible_slots: List[str]
    injury_status: Optional[str]
    injured: Optional[bool]
    percent_owned: Optional[float]
    percent_started: Optional[float]
    status: Optional[str]
    on_team_id: Optional[int]
    stats: List[PlayerStatLine]

class PlayerStatLine(TypedDict):
    season: Optional[int]
    scoring_period: Optional[int]
    projected: bool
    split_type: Optional[int]
    applied_total: Optional[float]
    applied_stats: Dict[str, float]
    stats: Dict[str, float]

class PlayerCard(TypedDict):
    player: Player
    applied_stat_total: Optional[float]

class Projection(TypedDict):
    player: Player
    scoring_period: int
    applied_total: Optional[float]

class ProTeam(TypedDict):
    team: Optional[str]
    espn_id: int
    abbrev: str
    location: str
    name: str
    bye_week: Optional[int]

class ProGame(TypedDict):
    id: int
    scoring_period: Optional[int]
    start: str
    home: Optional[str]
    away: Optional[str]
    start_time_tbd: Optional[bool]

class ProSchedule(TypedDict):
    season: int
    teams: List[ProTeam]
    games: List[ProGame]

class Team(TypedDict):
    id: int
    abbrev: str
    name: str
    playoff_seed: Optional[int]
    points: Optional[float]
    waiver_rank: Optional[int]
    record: TeamRecord
    owners: List[str]
    roster: List[RosterEntry]

class TeamRecord(TypedDict):
    wins: Optional[int]
    losses: Optional[int]
    ties: Optional[int]
    points_for: Optional[float]
    points_against: Optional[float]

class RosterEntry(TypedDict):
    lineup_slot: Optional[str]
    player: Player
    acquisition_type: Optional[str]

class TeamRoster(TypedDict):
    team_id: int
    entries: List[RosterEntry]

class Transaction(TypedDict):
    id: str
    kind: str
    status: Optional[str]
    scoring_period: Optional[int]
    team_id: Optional[int]
    bid_amount: Optional[float]
    process_date: Optional[str]
    proposed_date: Optional[str]
    items: List[TransactionItem]

class TransactionItem(TypedDict):
    item_type: str
    player_id: int
    from_team_id: Optional[int]
    to_team_id: Optional[int]

class SeasonWeek(TypedDict):
    season: int
    scoring_period: int

# models: end
