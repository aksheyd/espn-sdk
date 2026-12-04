use crate::error::Error;
use crate::models::transaction::{
    Transaction, TransactionItem, TransactionItemType, TransactionStatus, TransactionType,
};
use crate::payload;
use crate::wire::{millis_to_utc, require};

pub(crate) fn transactions_from_payload(raw: payload::League) -> Result<Vec<Transaction>, Error> {
    let mut out = Vec::with_capacity(raw.transactions.len());
    for t in raw.transactions {
        match transaction(t) {
            Ok(row) => out.push(row),
            Err(_) => continue,
        }
    }
    Ok(out)
}

fn transaction(raw: payload::Transaction) -> Result<Transaction, Error> {
    let id = require(raw.id.clone(), "transaction.id")?;
    let kind = raw.kind();
    let status = raw.status.as_deref().map(TransactionStatus::from_espn);
    let scoring_period = raw.scoring_period_id;
    let team_id = match raw.team_id {
        Some(0) | None => None,
        Some(id) => Some(id),
    };
    let process_date = match raw.process_date {
        None | Some(0) => None,
        Some(ms) => Some(millis_to_utc(ms)?),
    };
    let proposed_date = match raw.proposed_date {
        None | Some(0) => None,
        Some(ms) => Some(millis_to_utc(ms)?),
    };
    let mut items = Vec::new();
    for item in &raw.items {
        match item_from(item) {
            Ok(row) => items.push(row),
            Err(_) => continue,
        }
    }
    Ok(Transaction {
        id,
        kind,
        status,
        scoring_period,
        team_id,
        bid_amount: raw.bid_amount,
        process_date,
        proposed_date,
        items,
        raw,
    })
}

fn item_from(raw: &payload::TransactionItem) -> Result<TransactionItem, Error> {
    let item_type = raw
        .r#type
        .as_deref()
        .map(TransactionItemType::from_espn)
        .unwrap_or(TransactionItemType::Unknown);
    let player_id = require(raw.player_id, "transaction item.playerId")?;
    Ok(TransactionItem {
        item_type,
        player_id,
        from_team_id: raw
            .from_team_id
            .filter(|n| *n > 0)
            .and_then(|n| u32::try_from(n).ok()),
        to_team_id: raw
            .to_team_id
            .filter(|n| *n > 0)
            .and_then(|n| u32::try_from(n).ok()),
    })
}

pub(crate) fn filter_types(types: &[TransactionType]) -> Vec<&'static str> {
    types.iter().filter_map(|t| t.espn_name()).collect()
}
