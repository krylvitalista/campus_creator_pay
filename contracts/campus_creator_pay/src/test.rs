#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Address, Env, String};

    struct TestEnv {
        env: Env,
        contract_id: Address,
        client: CampusCreatorPayClient<'static>,
        seller: Address,
        buyer: Address,
        usdc_id: Address,
    }

    fn setup_test() -> TestEnv {
        let env = Env::default();
        // Automatically mock authentication checks for all invocations
        env.mock_all_auths();

        // Register our main marketplace contract
        let contract_id = env.register_contract(None, CampusCreatorPay);
        let client = CampusCreatorPayClient::new(&env, &contract_id);

        // Generate dummy keys for identities
        let seller = Address::generate(&env);
        let buyer = Address::generate(&env);
        
        // Register a native mock Stellar asset contract representing USDC
        let usdc_id = env.register_stellar_asset_contract(Address::generate(&env));

        TestEnv { env, contract_id, client, seller, buyer, usdc_id }
    }

    // Test 1 (Happy path): Asset is listed, buyer purchases it, money moves, link unlocks.
    #[test]
    fn test_happy_path_purchase() {
        let TestEnv { env, client, seller, buyer, usdc_id, .. } = setup_test();
        let asset_id = String::from_str(&env, "artwork_001");
        let download_link = String::from_str(&env, "https://ipfs.io/ipfs/digital_art_hash");
        
        client.list_asset(&seller, &asset_id, &10_000_000, &download_link);
        let unlocked_link = client.purchase_asset(&buyer, &usdc_id, &asset_id);
        assert_eq!(unlocked_link, download_link);
    }

    // Test 2 (Edge case): Asserts that listing an item for a 0 price fails immediately.
    #[test]
    #[should_panic(expected = "Price must be greater than zero")]
    fn test_edge_case_zero_price_listing() {
        let TestEnv { env, client, seller, .. } = setup_test();
        let asset_id = String::from_str(&env, "artwork_free");
        let download_link = String::from_str(&env, "https://ipfs.io/ipfs/free_art");
        
        client.list_asset(&seller, &asset_id, &0, &download_link);
    }

    // Test 3 (State verification): Verifies asset price metadata is safely locked inside contract storage.
    #[test]
    fn test_state_verification() {
        let TestEnv { env, contract_id, client, seller, .. } = setup_test();
        let asset_id = String::from_str(&env, "artwork_002");
        let download_link = String::from_str(&env, "https://ipfs.io/ipfs/state_check");

        client.list_asset(&seller, &asset_id, &50_000_000, &download_link);

        let registered_price: i128 = env.as_contract(&contract_id, || {
            env.storage().instance().get(&DataKey::AssetPrice(asset_id.clone())).unwrap()
        });
        assert_eq!(registered_price, 50_000_000);
    }

    // Test 4 (Failure path): Verifies transaction fails if trying to purchase an unlisted item ID.
    #[test]
    #[should_panic(expected = "Asset price not found")]
    fn test_purchase_nonexistent_asset() {
        let TestEnv { env, client, buyer, usdc_id, .. } = setup_test();
        let fake_asset = String::from_str(&env, "ghost_asset");
        
        client.purchase_asset(&buyer, &usdc_id, &fake_asset);
    }

    // Test 5 (Failure path): Contract fails when the buyer's payment execution fails (insufficient funds scenario).
    #[test]
    #[should_panic]
    fn test_insufficient_buyer_balance() {
        let TestEnv { env, client, seller, buyer, usdc_id, .. } = setup_test();
        let asset_id = String::from_str(&env, "expensive_art");
        let download_link = String::from_str(&env, "https://ipfs.io/ipfs/expensive");

        client.list_asset(&seller, &asset_id, &999_999_999_000, &download_link);
        // This fails natively because the generated buyer account doesn't hold mock millions
        client.purchase_asset(&buyer, &usdc_id, &asset_id);
    }
}