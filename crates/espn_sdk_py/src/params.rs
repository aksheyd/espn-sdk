use espn_sdk_core::{ActivityParams, Error, PlayerFilter, TransactionsParams};

pub(crate) fn player_filter(
    positions: Option<Vec<String>>,
    nfl_teams: Option<Vec<String>>,
    ids: Option<Vec<i64>>,
    name: Option<String>,
    sort: Option<String>,
    limit: Option<u32>,
) -> Result<PlayerFilter, Error> {
    let mut filter = PlayerFilter::new()
        .position_names(&positions.unwrap_or_default())?
        .nfl_team_names(&nfl_teams.unwrap_or_default())?
        .ids(ids.unwrap_or_default());
    if let Some(name) = name {
        filter = filter.name(name);
    }
    if let Some(sort) = sort {
        filter = filter.sort_name(&sort)?;
    }
    Ok(match limit {
        Some(limit) => filter.limit(limit),
        None => filter,
    })
}

pub(crate) fn activity_params(season: u16, limit: Option<u32>) -> ActivityParams {
    let params = ActivityParams::new(season);
    match limit {
        Some(limit) => params.limit(limit),
        None => params,
    }
}

pub(crate) fn transactions_params(
    season: u16,
    start: u16,
    end: u16,
    types: Option<Vec<String>>,
) -> Result<TransactionsParams, Error> {
    let params = TransactionsParams::new(season, start, end);
    match types {
        Some(types) => params.type_names(&types),
        None => Ok(params),
    }
}
