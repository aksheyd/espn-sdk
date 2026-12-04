use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::de::{self, Extras};
use crate::generated::{TransactionItemType, TransactionStatus, TransactionType};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionsBody {
    #[serde(default)]
    pub transactions: Vec<Transaction>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transaction {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub r#type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub status: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub execution_type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub team_id: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub member_id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_u16")]
    pub scoring_period_id: Option<u16>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub bid_amount: Option<f64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_acting_as_team_owner: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_league_manager: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_pending: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub process_date: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub proposed_date: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub rating: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub related_transaction_id: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub skip_transaction_counters: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub sub_order: Option<i64>,
    #[serde(default)]
    pub items: Vec<TransactionItem>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl Transaction {
    pub fn kind(&self) -> TransactionType {
        self.r#type
            .as_deref()
            .map(TransactionType::from_espn)
            .unwrap_or(TransactionType::Unknown)
    }

    pub fn status_enum(&self) -> TransactionStatus {
        self.status
            .as_deref()
            .map(TransactionStatus::from_espn)
            .unwrap_or(TransactionStatus::Unknown)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionItem {
    #[serde(default, deserialize_with = "de::opt_smol")]
    pub r#type: Option<SmolStr>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub player_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub from_team_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub to_team_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub from_lineup_slot_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_i64")]
    pub to_lineup_slot_id: Option<i64>,
    #[serde(default, deserialize_with = "de::opt_bool")]
    pub is_keeper: Option<bool>,
    #[serde(default, deserialize_with = "de::opt_u32")]
    pub overall_pick_number: Option<u32>,
    #[serde(default, deserialize_with = "de::opt_f64")]
    pub acquisition_budget: Option<f64>,
    #[serde(flatten, default = "de::empty_extras")]
    pub extras: Extras,
}

impl TransactionItem {
    pub fn kind(&self) -> TransactionItemType {
        self.r#type
            .as_deref()
            .map(TransactionItemType::from_espn)
            .unwrap_or(TransactionItemType::Unknown)
    }
}
