#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Bytes, Env};

soroban_sdk::contractmeta!(key = "desc", val = "StellarOid Earn: Certificate Registry");

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    CertOwner(Bytes),
    CertHash(Bytes),
}

pub const XLM_REWARD: i128 = 10_000_000;

#[contract]
pub struct CertContract;

#[contractimpl]
impl CertContract {
    pub fn register_cert(env: Env, student: Address, cert_hash: Bytes) -> i128 {
        student.require_auth();

        let owner_key = DataKey::CertOwner(cert_hash.clone());
        if env.storage().persistent().has(&owner_key) {
            panic!("AlreadyRegistered");
        }

        env.storage().persistent().set(&owner_key, &student);
        env.storage().persistent().set(&DataKey::CertHash(cert_hash.clone()), &cert_hash);

        env.events().publish(
            (symbol_short!("CERT"), symbol_short!("reg")),
            (student, cert_hash),
        );

        XLM_REWARD
    }

    pub fn get_cert_owner(env: Env, cert_hash: Bytes) -> Option<Address> {
        env.storage().persistent().get(&DataKey::CertOwner(cert_hash))
    }

    pub fn get_cert_hash(env: Env, cert_hash: Bytes) -> Option<Bytes> {
        env.storage().persistent().get(&DataKey::CertHash(cert_hash))
    }
}

#[cfg(test)]
mod tests;