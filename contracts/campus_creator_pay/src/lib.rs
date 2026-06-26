#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, String};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    AssetPrice(String),    // Maps Digital Asset ID -> Price (in USDC base units)
    AssetSeller(String),   // Maps Digital Asset ID -> Student's Wallet Address
    AssetDownload(String), // Maps Digital Asset ID -> Secure IPFS Download Link
}

#[contract]
pub struct CampusCreatorPay;

#[contractimpl]
impl CampusCreatorPay {
    /// Registers a digital art asset for sale with a target price and secure download link.
    pub fn list_asset(env: Env, seller: Address, asset_id: String, price: i128, download_link: String) {
        // Authenticate that the student calling this function owns the seller identity
        seller.require_auth();
        assert!(price > 0, "Price must be greater than zero");

        // Save asset properties directly into the smart contract instance storage
        env.storage().instance().set(&DataKey::AssetPrice(asset_id.clone()), &price);
        env.storage().instance().set(&DataKey::AssetSeller(asset_id.clone()), &seller);
        env.storage().instance().set(&DataKey::AssetDownload(asset_id), &download_link);
    }

    /// Verifies buyer payment via Stellar USDC, routes funds to the student, and instantly returns the download link.
    pub fn purchase_asset(env: Env, buyer: Address, usdc_token: Address, asset_id: String) -> String {
        // Authenticate that the buyer is signing this purchase request
        buyer.require_auth();

        // Retrieve asset information from contract storage
        let price: i128 = env.storage().instance().get(&DataKey::AssetPrice(asset_id.clone())).expect("Asset price not found");
        let seller: Address = env.storage().instance().get(&DataKey::AssetSeller(asset_id.clone())).expect("Asset seller not found");
        let download_link: String = env.storage().instance().get(&DataKey::AssetDownload(asset_id)).expect("Asset download link not found");

        // Use Soroban's native cross-contract token client to move USDC from buyer to seller
        let client = token::Client::new(&env, &usdc_token);
        client.transfer(&buyer, &seller, &price);

        // If the transfer succeeds without a panic, return the unlocked payload back to the app UI
        download_link
    }
}