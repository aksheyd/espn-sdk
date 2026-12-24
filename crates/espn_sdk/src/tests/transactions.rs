use crate::tests::{fixture, json_ok, Servers};
use crate::{TransactionType, TransactionsParams};
use wiremock::matchers::{method, query_param};
use wiremock::Mock;

#[tokio::test]
async fn transactions_default_filter_and_week_range() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(query_param("view", "mTransactions2"))
        .and(query_param("scoringPeriodId", "1"))
        .respond_with(json_ok(&fixture("transactions.json")))
        .expect(1)
        .mount(&servers.fantasy)
        .await;
    Mock::given(method("GET"))
        .and(query_param("view", "mTransactions2"))
        .and(query_param("scoringPeriodId", "2"))
        .respond_with(json_ok(&fixture("transactions.json")))
        .expect(1)
        .mount(&servers.fantasy)
        .await;

    let txns = client
        .transactions(TransactionsParams::new(2025, 1, 2))
        .await
        .unwrap();
    assert_eq!(txns.len(), 16);
    assert!(txns.iter().any(|t| t.kind == TransactionType::Waiver));
    assert!(txns.iter().any(|t| t.kind == TransactionType::FreeAgent));
    assert!(txns.iter().any(|t| t.kind == TransactionType::TradeAccept));
}

#[tokio::test]
async fn transactions_custom_types() {
    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .and(query_param("view", "mTransactions2"))
        .respond_with(json_ok(&fixture("transactions.json")))
        .mount(&servers.fantasy)
        .await;
    let params = TransactionsParams::new(2025, 1, 1).types(vec![TransactionType::Waiver]);
    let txns = client.transactions(params).await.unwrap();
    assert!(!txns.is_empty());
}

#[tokio::test]
async fn transactions_range_longer_than_a_season_is_input_error() {
    use crate::error::Error;

    let servers = Servers::start().await;
    let client = servers.client(123456);
    Mock::given(method("GET"))
        .respond_with(json_ok("{}"))
        .expect(0)
        .mount(&servers.fantasy)
        .await;
    let err = client
        .transactions(TransactionsParams::new(2025, 1, 24))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::InvalidWeekRange));
    let err = client
        .transactions(TransactionsParams::new(2025, 5, 4))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::InvalidWeekRange));
}

#[test]
fn type_names_set_the_filter_and_reject_unknown_names() {
    let params = TransactionsParams::new(2025, 1, 1)
        .type_names(&["WAIVER", "TRADE_VETO"])
        .unwrap();
    assert_eq!(
        params.types,
        [TransactionType::Waiver, TransactionType::TradeVeto]
    );
    let err = TransactionsParams::new(2025, 1, 1)
        .type_names(&["waiver"])
        .unwrap_err();
    assert!(matches!(err, crate::Error::InvalidTransactionType));
}

#[test]
fn every_type_espn_accepts_has_a_name() {
    let accepted = [
        "DRAFT",
        "TRADE_ACCEPT",
        "WAIVER",
        "TRADE_VETO",
        "FUTURE_ROSTER",
        "ROSTER",
        "RETRO_ROSTER",
        "TRADE_PROPOSAL",
        "TRADE_UPHOLD",
        "FREEAGENT",
        "TRADE_DECLINE",
        "WAIVER_ERROR",
        "TRADE_ERROR",
    ];
    let params = TransactionsParams::new(2025, 1, 1)
        .type_names(&accepted)
        .unwrap();
    assert_eq!(
        crate::wire::transaction::filter_types(&params.types),
        accepted
    );
    let named = <TransactionType as strum::IntoEnumIterator>::iter().count();
    assert_eq!(named, accepted.len() + 1, "one more for Unknown");
}
