#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, token, Env, String};

fn setup() -> (Env, ContractClient, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);
    let user = Address::generate(&env);
    (env, client, user)
}

#[test]
fn test_record_and_verify_consent_allow() {
    let (_env, client, user) = setup();
    let hash = String::from_str(&_env, "QmXf1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0");
    client.record_consent(&user, &hash, &String::from_str(&_env, "allow"));

    let record = client.verify_consent(&user, &hash).unwrap();
    assert_eq!(record.data_hash, hash);
    assert_eq!(record.decision, String::from_str(&_env, "allow"));
    assert_eq!(record.premium, false);
    assert_eq!(record.user, user);
}

#[test]
fn test_record_and_verify_consent_deny() {
    let (_env, client, user) = setup();
    let hash = String::from_str(&_env, "QmDenyHash123");
    client.record_consent(&user, &hash, &String::from_str(&_env, "deny"));

    let record = client.verify_consent(&user, &hash).unwrap();
    assert_eq!(record.decision, String::from_str(&_env, "deny"));
}

#[test]
fn test_verify_nonexistent_consent() {
    let (_env, client, user) = setup();
    let hash = String::from_str(&_env, "QmNonexistent");
    let result = client.verify_consent(&user, &hash);
    assert!(result.is_none());
}

#[test]
fn test_get_user_consents_empty() {
    let (_env, client, user) = setup();
    let consents = client.get_user_consents(&user);
    assert_eq!(consents.len(), 0);
}

#[test]
fn test_get_user_consents_multiple() {
    let (_env, client, user) = setup();
    let hash1 = String::from_str(&_env, "hash1");
    let hash2 = String::from_str(&_env, "hash2");
    let hash3 = String::from_str(&_env, "hash3");

    client.record_consent(&user, &hash1, &String::from_str(&_env, "allow"));
    client.record_consent(&user, &hash2, &String::from_str(&_env, "deny"));
    client.record_consent(&user, &hash3, &String::from_str(&_env, "allow"));

    let consents = client.get_user_consents(&user);
    assert_eq!(consents.len(), 3);

    let decisions: Vec<String> = consents.iter().map(|r| r.decision).collect();
    assert_eq!(decisions.get(0).unwrap(), String::from_str(&_env, "allow"));
    assert_eq!(decisions.get(1).unwrap(), String::from_str(&_env, "deny"));
    assert_eq!(decisions.get(2).unwrap(), String::from_str(&_env, "allow"));
}

#[test]
#[should_panic(expected = "decision must be 'allow' or 'deny'")]
fn test_invalid_decision() {
    let (_env, client, user) = setup();
    client.record_consent(&user, &String::from_str(&_env, "hash"), &String::from_str(&_env, "maybe"));
}

#[test]
#[should_panic(expected = "consent already recorded for this data hash")]
fn test_duplicate_consent() {
    let (_env, client, user) = setup();
    let hash = String::from_str(&_env, "duplicate_hash");
    client.record_consent(&user, &hash, &String::from_str(&_env, "allow"));
    client.record_consent(&user, &hash, &String::from_str(&_env, "deny"));
}

#[test]
fn test_different_users_independent() {
    let _env = Env::default();
    _env.mock_all_auths();
    let contract_id = _env.register(Contract, ());
    let client = ContractClient::new(&_env, &contract_id);
    let user1 = Address::generate(&_env);
    let user2 = Address::generate(&_env);
    let hash = String::from_str(&_env, "same_hash");

    client.record_consent(&user1, &hash, &String::from_str(&_env, "allow"));
    client.record_consent(&user2, &hash, &String::from_str(&_env, "deny"));

    let r1 = client.verify_consent(&user1, &hash).unwrap();
    assert_eq!(r1.decision, String::from_str(&_env, "allow"));

    let r2 = client.verify_consent(&user2, &hash).unwrap();
    assert_eq!(r2.decision, String::from_str(&_env, "deny"));
}

#[test]
fn test_pay_for_receipt() {
    let _env = Env::default();
    _env.mock_all_auths();
    let contract_id = _env.register(Contract, ());
    let client = ContractClient::new(&_env, &contract_id);
    let user = Address::generate(&_env);

    // Register a token contract for testing
    let token_id = _env.register_stellar_asset_contract(user.clone());
    let token_client = token::Client::new(&_env, &token_id);

    // Mint some tokens to user
    token_client.mint(&user, &1000i128);

    let hash = String::from_str(&_env, "paid_hash");
    client.record_consent(&user, &hash, &String::from_str(&_env, "allow"));

    // Pay for receipt
    client.pay_for_receipt(&user, &token_id, &hash, &100i128);

    // Verify premium status
    let record = client.verify_consent(&user, &hash).unwrap();
    assert_eq!(record.premium, true);

    // Verify token was transferred
    let contract_balance = token_client.balance(&contract_id);
    assert_eq!(contract_balance, 100i128);
}

#[test]
fn test_consent_timestamp_set() {
    let (_env, client, user) = setup();
    let hash = String::from_str(&_env, "ts_hash");
    client.record_consent(&user, &hash, &String::from_str(&_env, "allow"));
    let record = client.verify_consent(&user, &hash).unwrap();
    assert!(record.timestamp > 0);
}

#[test]
fn test_isolated_consents_per_user() {
    let (_env, client, user) = setup();
    let hash = String::from_str(&_env, "hash1");
    client.record_consent(&user, &hash, &String::from_str(&_env, "allow"));

    let consents = client.get_user_consents(&user);
    assert_eq!(consents.len(), 1);

    // Verify the record has all fields
    let record = consents.get(0).unwrap();
    assert_eq!(record.data_hash, hash);
    assert_eq!(record.user, user);
}

#[test]
fn test_pay_for_nonexistent_consent() {
    let _env = Env::default();
    _env.mock_all_auths();
    let contract_id = _env.register(Contract, ());
    let client = ContractClient::new(&_env, &contract_id);
    let user = Address::generate(&_env);
    let token_id = _env.register_stellar_asset_contract(user.clone());

    let result = client.try_pay_for_receipt(
        &user,
        &token_id,
        &String::from_str(&_env, "no_record"),
        &50i128,
    );
    assert!(result.is_err());
}
