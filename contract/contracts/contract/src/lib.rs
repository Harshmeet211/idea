#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, String, Symbol, Vec};

#[contracttype]
#[derive(Clone)]
pub struct ConsentRecord {
    pub data_hash: String,
    pub decision: String,
    pub timestamp: u64,
    pub user: Address,
    pub premium: bool,
}

#[contracttype]
pub enum DataKey {
    UserConsents(Address),
}

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    pub fn record_consent(env: Env, user: Address, data_hash: String, decision: String) {
        user.require_auth();
        assert!(
            decision == String::from_str(&env, "allow")
                || decision == String::from_str(&env, "deny"),
            "decision must be 'allow' or 'deny'"
        );

        let key = (user.clone(), data_hash.clone());
        assert!(
            !env.storage().persistent().has(&key),
            "consent already recorded for this data hash"
        );

        let record = ConsentRecord {
            data_hash: data_hash.clone(),
            decision,
            timestamp: env.ledger().timestamp(),
            user: user.clone(),
            premium: false,
        };
        env.storage().persistent().set(&key, &record);

        let mut hashes: Vec<String> = env
            .storage()
            .persistent()
            .get(&DataKey::UserConsents(user.clone()))
            .unwrap_or(Vec::new(&env));
        hashes.push_back(data_hash);
        env.storage()
            .persistent()
            .set(&DataKey::UserConsents(user), &hashes);

        env.events().publish(
            (Symbol::new(&env, "consent_recorded"),),
            (record.user, record.data_hash, record.decision, record.timestamp),
        );
    }

    pub fn verify_consent(env: Env, user: Address, data_hash: String) -> Option<ConsentRecord> {
        env.storage().persistent().get(&(user, data_hash))
    }

    pub fn get_user_consents(env: Env, user: Address) -> Vec<ConsentRecord> {
        let hashes: Vec<String> = env
            .storage()
            .persistent()
            .get(&DataKey::UserConsents(user.clone()))
            .unwrap_or(Vec::new(&env));
        let mut records: Vec<ConsentRecord> = Vec::new(&env);
        for hash in hashes.iter() {
            let key = (user.clone(), hash.clone());
            if let Some(record) = env.storage().persistent().get::<_, ConsentRecord>(&key) {
                records.push_back(record);
            }
        }
        records
    }

    pub fn pay_for_receipt(
        env: Env,
        user: Address,
        token: Address,
        data_hash: String,
        amount: i128,
    ) {
        user.require_auth();
        let key = (user.clone(), data_hash.clone());
        let mut record: ConsentRecord = env
            .storage()
            .persistent()
            .get(&key)
            .expect("consent not found");
        assert!(!record.premium, "receipt already paid");
        record.premium = true;
        env.storage().persistent().set(&key, &record);

        token::Client::new(&env, &token).transfer(
            &user,
            &env.current_contract_address(),
            &amount,
        );

        env.events().publish(
            (Symbol::new(&env, "receipt_paid"),),
            (user, data_hash, amount),
        );
    }
}

mod test;
