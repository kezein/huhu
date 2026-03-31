#[cfg(test)]
mod tests {
    use soroban_sdk::{
        testutils::Address as _,
        Address, Bytes, Env,

        
    };


    use crate::{CertContract, CertContractClient, XLM_REWARD};

    // Helper: create a dummy certificate hash
    fn make_cert_hash(env: &Env, value: &str) -> Bytes {
        Bytes::from_slice(env, value.as_bytes())
    }

    // ─────────────────────────────────────────────────────────────────────────
    // TEST 1 — Happy Path
    // Certificate is successfully registered, student receives XLM reward
    // ─────────────────────────────────────────────────────────────────────────
    #[test]
    fn test_happy_path_register_and_reward() {
        // Arrange
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register_contract(None, CertContract);
        let client = CertContractClient::new(&env, &contract_id);

        let student: Address = Address::generate(&env);
        let cert_hash = make_cert_hash(&env, "CERT-HASH-UST-2024-BSCS-MARIA");

        // Act
        let reward = client.register_cert(&student, &cert_hash);

        // Assert
        assert_eq!(reward, XLM_REWARD);
    }

    // ─────────────────────────────────────────────────────────────────────────
    // TEST 2 — Edge Case: Duplicate Registration
    // Same certificate hash registered twice must be rejected
    // ─────────────────────────────────────────────────────────────────────────
    #[test]
    #[should_panic(expected = "AlreadyRegistered")]
    fn test_duplicate_cert_rejected() {
        // Arrange
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register_contract(None, CertContract);
        let client = CertContractClient::new(&env, &contract_id);

        let student: Address = Address::generate(&env);
        let cert_hash = make_cert_hash(&env, "CERT-HASH-DLSU-2024-BSIT-JOSE");

        // First registration — should succeed
        client.register_cert(&student, &cert_hash);

        // Second registration — must panic with AlreadyRegistered
        client.register_cert(&student, &cert_hash);
    }

    // ─────────────────────────────────────────────────────────────────────────
    // TEST 3 — State Verification
    // Storage correctly reflects the certificate owner and hash
    // ─────────────────────────────────────────────────────────────────────────
    #[test]
    fn test_state_reflects_owner_and_hash() {
        // Arrange
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register_contract(None, CertContract);
        let client = CertContractClient::new(&env, &contract_id);

        let student: Address = Address::generate(&env);
        let cert_hash = make_cert_hash(&env, "CERT-HASH-ADMU-2024-BSECE-ANA");

        // Act
        client.register_cert(&student, &cert_hash);

        // Assert 1 — correct owner stored
        let stored_owner = client
            .get_cert_owner(&cert_hash)
            .expect("Owner should exist in storage");

        assert_eq!(stored_owner, student);

        // Assert 2 — correct hash stored
        let stored_hash = client
            .get_cert_hash(&cert_hash)
            .expect("Hash should exist in storage");

        assert_eq!(stored_hash, cert_hash);
    }
}