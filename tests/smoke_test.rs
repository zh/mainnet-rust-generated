/// Smoke tests against the public mainnet-cash REST API.
use mainnet::apis::configuration::Configuration;
use mainnet::apis::wallet_api;
use mainnet::models::{
    BalanceRequest, WalletRequest,
    wallet_request::{Network, Type},
};

fn config() -> Configuration {
    let mut cfg = Configuration::default();
    cfg.base_path = "https://rest-unstable.mainnet.cash".to_string();
    cfg
}

#[tokio::test]
async fn test_create_wallet() {
    let resp = wallet_api::create_wallet(&config(), WalletRequest {
        r#type: Some(Type::Seed),
        network: Some(Network::Mainnet),
        name: None,
    }).await;
    assert!(resp.is_ok(), "create_wallet failed: {:?}", resp.err());
    let w = resp.unwrap();
    let addr = w.cashaddr.expect("no cashaddr");
    assert!(addr.starts_with("bitcoincash:"), "unexpected: {}", addr);
    assert!(w.wallet_id.is_some());
    println!("Created wallet: {}", addr);
}

#[tokio::test]
async fn test_balance_new_wallet() {
    let cfg = config();
    let w = wallet_api::create_wallet(&cfg, WalletRequest {
        r#type: Some(Type::Wif),
        network: Some(Network::Mainnet),
        name: None,
    }).await.unwrap();

    let bal = wallet_api::balance(&cfg, BalanceRequest {
        wallet_id: w.wallet_id.unwrap(),
        slp_semi_aware: None,
    }).await;
    assert!(bal.is_ok(), "balance failed: {:?}", bal.err());
    println!("Balance: {:?} sat", bal.unwrap().sat);
}

#[tokio::test]
async fn test_token_deposit_address() {
    let cfg = config();
    let w = wallet_api::create_wallet(&cfg, WalletRequest {
        r#type: Some(Type::Wif),
        network: Some(Network::Mainnet),
        name: None,
    }).await.unwrap();

    let req = serde_json::json!({ "walletId": w.wallet_id.unwrap() });
    let resp = wallet_api::token_deposit_address(&cfg, serde_json::from_value(req).unwrap()).await;
    assert!(resp.is_ok(), "token_deposit_address failed: {:?}", resp.err());
    let addr = resp.unwrap().cashaddr.expect("no cashaddr");
    assert!(addr.starts_with("bitcoincash:z"), "expected z-prefix: {}", addr);
    println!("Token address: {}", addr);
}
