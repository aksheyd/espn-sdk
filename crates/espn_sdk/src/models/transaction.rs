use serde::Serialize;
use smol_str::SmolStr;
use time::OffsetDateTime;

use crate::ser;

pub use crate::generated::{TransactionItemType, TransactionStatus, TransactionType};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Transaction {
    pub id: SmolStr,
    #[serde(serialize_with = "ser::shown")]
    pub kind: TransactionType,
    #[serde(serialize_with = "ser::shown_opt")]
    pub status: Option<TransactionStatus>,
    pub scoring_period: Option<u16>,
    pub team_id: Option<u32>,
    pub bid_amount: Option<f64>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub process_date: Option<OffsetDateTime>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub proposed_date: Option<OffsetDateTime>,
    pub items: Vec<TransactionItem>,
    #[serde(skip)]
    pub raw: crate::payload::Transaction,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct TransactionItem {
    #[serde(serialize_with = "ser::shown")]
    pub item_type: TransactionItemType,
    pub player_id: i64,
    pub from_team_id: Option<u32>,
    pub to_team_id: Option<u32>,
}
