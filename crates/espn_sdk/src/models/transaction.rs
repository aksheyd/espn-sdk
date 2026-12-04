use smol_str::SmolStr;
use time::OffsetDateTime;

pub use crate::generated::{TransactionItemType, TransactionStatus, TransactionType};

#[derive(Clone, Debug, PartialEq)]
pub struct Transaction {
    pub id: SmolStr,
    pub kind: TransactionType,
    pub status: Option<TransactionStatus>,
    pub scoring_period: Option<u16>,
    pub team_id: Option<u32>,
    pub bid_amount: Option<f64>,
    pub process_date: Option<OffsetDateTime>,
    pub proposed_date: Option<OffsetDateTime>,
    pub items: Vec<TransactionItem>,
    pub raw: crate::payload::Transaction,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransactionItem {
    pub item_type: TransactionItemType,
    pub player_id: i64,
    pub from_team_id: Option<u32>,
    pub to_team_id: Option<u32>,
}
