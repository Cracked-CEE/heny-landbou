#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env, String};

use land_registry::{
    types::{LandStatus, Location},
    LandNft, LandNftClient, LandRegistry, LandRegistryClient,
};

// ─────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────

fn deploy_contracts(env: &Env) -> (LandRegistryClient, LandNftClient, Address, Address) {
    let admin = Address::generate(env);

    // TODO: deploy LandNft contract
    // let nft_id = env.register_contract(None, LandNft);
    // let nft_client = LandNftClient::new(env, &nft_id);

    // TODO: deploy LandRegistry contract
    // let registry_id = env.register_contract(None, LandRegistry);
    // let registry_client = LandRegistryClient::new(env, &registry_id);

    // TODO: initialize both contracts
    // nft_client.initialize(&admin, &registry_id);
    // registry_client.initialize(&admin, &nft_id);

    todo!("Implement deploy_contracts test helper")
}

fn sample_location() -> Location {
    Location {
        latitude: 6_524_000,  // 6.524000 degrees N
        longitude: 3_379_000, // 3.379000 degrees E
    }
}

// ─────────────────────────────────────────────
// Registration tests
// ─────────────────────────────────────────────

#[test]
fn test_register_land_success() {
    // TODO: implement
    // 1. Deploy contracts
    // 2. Create an owner address
    // 3. Call registry_client.register_land(&owner, &sample_location(), &100u64, &String::from_str(&env, "residential"))
    // 4. Assert returned land_id is a valid 9-digit number
    // 5. Assert registry_client.get_land_count() == 1
    // 6. Assert registry_client.get_land(&land_id).owner == owner
    // 7. Assert nft_client.is_locked(&land_id) == true (minted in locked state)
    todo!("Implement test_register_land_success")
}

#[test]
fn test_register_land_zero_area_fails() {
    // TODO: implement
    // 1. Deploy contracts
    // 2. Call register_land with area = 0
    // 3. Assert the call returns LandRegistryError::AreaNotZero
    todo!("Implement test_register_land_zero_area_fails")
}

// ─────────────────────────────────────────────
// Inspector workflow tests
// ─────────────────────────────────────────────

#[test]
fn test_add_and_approve_inspector() {
    // TODO: implement
    // 1. Deploy contracts with admin
    // 2. Call add_inspector(&admin, &inspector)
    // 3. Assert is_inspector(&inspector) == true
    // 4. Register a land, set_land_inspector(&admin, &land_id, &inspector)
    // 5. Call approve_land(&inspector, &land_id)
    // 6. Assert get_land_status(&land_id) == LandStatus::Approved
    // 7. Assert nft_client.is_locked(&land_id) == false (unlocked after approval)
    todo!("Implement test_add_and_approve_inspector")
}

#[test]
fn test_reject_land() {
    // TODO: implement
    // 1. Deploy, register land, assign inspector
    // 2. Call reject_land(&inspector, &land_id)
    // 3. Assert get_land_status(&land_id) == LandStatus::Rejected
    // 4. Assert land is NOT in get_pending_approvals()
    // 5. Assert nft remains locked
    todo!("Implement test_reject_land")
}

#[test]
fn test_non_inspector_cannot_approve() {
    // TODO: implement
    // 1. Deploy, register land, assign inspector A
    // 2. Try to approve_land with a different inspector B
    // 3. Assert the call returns LandRegistryError::NotInspector
    todo!("Implement test_non_inspector_cannot_approve")
}

// ─────────────────────────────────────────────
// Transfer tests
// ─────────────────────────────────────────────

#[test]
fn test_transfer_land_success() {
    // TODO: implement
    // 1. Deploy, register land, approve it
    // 2. Call transfer_land(&owner, &land_id, &new_owner)
    // 3. Assert get_land(&land_id).owner == new_owner
    // 4. Assert nft_client.owner_of(&land_id) == new_owner
    // 5. Assert get_lands_by_owner(&owner) does not contain land_id
    // 6. Assert get_lands_by_owner(&new_owner) contains land_id
    todo!("Implement test_transfer_land_success")
}

#[test]
fn test_transfer_pending_land_fails() {
    // TODO: implement
    // 1. Deploy, register land (status = Pending)
    // 2. Try to transfer_land
    // 3. Assert the call returns LandRegistryError::LandNotApproved
    todo!("Implement test_transfer_pending_land_fails")
}

// ─────────────────────────────────────────────
// Marketplace tests
// ─────────────────────────────────────────────

#[test]
fn test_create_and_cancel_listing() {
    // TODO: implement
    // 1. Deploy, register, approve land
    // 2. Call create_listing(&owner, &land_id, &1_000_000i128)
    // 3. Assert listing is in get_active_listings()
    // 4. Call cancel_listing(&owner, &listing_id)
    // 5. Assert listing is removed from get_active_listings()
    // 6. Assert get_listing(&listing_id).status == ListingStatus::Cancelled
    todo!("Implement test_create_and_cancel_listing")
}

#[test]
fn test_buy_land_success() {
    // TODO: implement
    // 1. Deploy, register, approve land, create listing
    // 2. Fund the buyer account with sufficient XLM via the test token interface
    // 3. Call buy_land(&buyer, &listing_id)
    // 4. Assert get_land(&land_id).owner == buyer
    // 5. Assert nft_client.owner_of(&land_id) == buyer
    // 6. Assert get_listing(&listing_id).status == ListingStatus::Sold
    // 7. Assert listing is removed from get_active_listings()
    todo!("Implement test_buy_land_success")
}

#[test]
fn test_cannot_buy_own_land() {
    // TODO: implement
    // 1. Deploy, register, approve land, create listing as owner
    // 2. Attempt buy_land with the same owner address as buyer
    // 3. Assert the call returns LandRegistryError::CannotBuyOwnLand
    todo!("Implement test_cannot_buy_own_land")
}

// ─────────────────────────────────────────────
// User role tests
// ─────────────────────────────────────────────

#[test]
fn test_get_user_type() {
    // TODO: implement
    // 1. Deploy contracts with admin
    // 2. Assert get_user_type(&admin) == "admin"
    // 3. Add an inspector; assert get_user_type(&inspector) == "inspector"
    // 4. Register a land as owner; assert get_user_type(&owner) == "owner"
    // 5. Assert get_user_type(&unknown) == "none"
    todo!("Implement test_get_user_type")
}
