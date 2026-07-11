#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env, String};

use land_registry::{
    types::{LandStatus, ListingStatus, Location},
    errors::{LandRegistryError, LandNftError},
    LandNft, LandNftClient, LandRegistry, LandRegistryClient,
};

// ─────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────

fn deploy_contracts(env: &Env) -> (LandRegistryClient, LandNftClient, Address, Address) {
    let admin = Address::generate(env);

    let nft_id = env.register_contract(None, LandNft);
    let nft_client = LandNftClient::new(env, &nft_id);

    let registry_id = env.register_contract(None, LandRegistry);
    let registry_client = LandRegistryClient::new(env, &registry_id);

    nft_client.initialize(&admin, &registry_id).unwrap();
    registry_client.initialize(&admin, &nft_id).unwrap();

    (registry_client, nft_client, admin, registry_id)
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
    let env = Env::default();
    env.mock_all_auths();

    let (registry_client, nft_client, _, _) = deploy_contracts(&env);
    let owner = Address::generate(&env);

    let land_id = registry_client.register_land(
        &owner,
        &sample_location(),
        &100u64,
        &String::from_str(&env, "residential"),
    ).unwrap();

    assert!(land_id > 0);
    assert!(land_id < 1_000_000_000);
    assert_eq!(registry_client.get_land_count(), 1);
    assert_eq!(registry_client.get_land(&land_id).unwrap().owner, owner);
    assert_eq!(nft_client.is_locked(&land_id), true);
}

#[test]
fn test_register_land_zero_area_fails() {
    let env = Env::default();
    env.mock_all_auths();

    let (registry_client, _, _, _) = deploy_contracts(&env);
    let owner = Address::generate(&env);

    let res = registry_client.try_register_land(
        &owner,
        &sample_location(),
        &0u64,
        &String::from_str(&env, "residential"),
    );

    assert_eq!(
        res.err().unwrap(),
        Ok(soroban_sdk::Error::from_contract_error(
            LandRegistryError::AreaNotZero as u32
        ))
    );
}

// ─────────────────────────────────────────────
// Inspector workflow tests
// ─────────────────────────────────────────────

#[test]
fn test_add_and_approve_inspector() {
    let env = Env::default();
    env.mock_all_auths();

    let (registry_client, nft_client, admin, _) = deploy_contracts(&env);
    let inspector = Address::generate(&env);
    let owner = Address::generate(&env);

    registry_client.add_inspector(&admin, &inspector).unwrap();
    assert_eq!(registry_client.is_inspector(&inspector), true);

    let land_id = registry_client.register_land(
        &owner,
        &sample_location(),
        &100u64,
        &String::from_str(&env, "residential"),
    ).unwrap();

    registry_client.set_land_inspector(&admin, &land_id, &inspector).unwrap();
    registry_client.approve_land(&inspector, &land_id).unwrap();

    assert_eq!(
        registry_client.get_land_status(&land_id).unwrap(),
        LandStatus::Approved
    );
    assert_eq!(nft_client.is_locked(&land_id), false);
}

#[test]
fn test_reject_land() {
    let env = Env::default();
    env.mock_all_auths();

    let (registry_client, nft_client, admin, _) = deploy_contracts(&env);
    let inspector = Address::generate(&env);
    let owner = Address::generate(&env);

    registry_client.add_inspector(&admin, &inspector).unwrap();
    let land_id = registry_client.register_land(
        &owner,
        &sample_location(),
        &100u64,
        &String::from_str(&env, "residential"),
    ).unwrap();

    registry_client.set_land_inspector(&admin, &land_id, &inspector).unwrap();
    registry_client.reject_land(&inspector, &land_id).unwrap();

    assert_eq!(
        registry_client.get_land_status(&land_id).unwrap(),
        LandStatus::Rejected
    );
    assert_eq!(registry_client.get_pending_approvals().contains(&land_id), false);
    assert_eq!(nft_client.is_locked(&land_id), true);
}

#[test]
fn test_non_inspector_cannot_approve() {
    let env = Env::default();
    env.mock_all_auths();

    let (registry_client, _, admin, _) = deploy_contracts(&env);
    let inspector_a = Address::generate(&env);
    let inspector_b = Address::generate(&env);
    let owner = Address::generate(&env);

    registry_client.add_inspector(&admin, &inspector_a).unwrap();
    registry_client.add_inspector(&admin, &inspector_b).unwrap();

    let land_id = registry_client.register_land(
        &owner,
        &sample_location(),
        &100u64,
        &String::from_str(&env, "residential"),
    ).unwrap();

    registry_client.set_land_inspector(&admin, &land_id, &inspector_a).unwrap();

    let res = registry_client.try_approve_land(&inspector_b, &land_id);
    assert_eq!(
        res.err().unwrap(),
        Ok(soroban_sdk::Error::from_contract_error(
            LandRegistryError::NotInspector as u32
        ))
    );
}

// ─────────────────────────────────────────────
// Transfer tests
// ─────────────────────────────────────────────

#[test]
fn test_transfer_land_success() {
    let env = Env::default();
    env.mock_all_auths();

    let (registry_client, nft_client, admin, _) = deploy_contracts(&env);
    let inspector = Address::generate(&env);
    let owner = Address::generate(&env);
    let new_owner = Address::generate(&env);

    registry_client.add_inspector(&admin, &inspector).unwrap();
    let land_id = registry_client.register_land(
        &owner,
        &sample_location(),
        &100u64,
        &String::from_str(&env, "residential"),
    ).unwrap();

    registry_client.set_land_inspector(&admin, &land_id, &inspector).unwrap();
    registry_client.approve_land(&inspector, &land_id).unwrap();

    registry_client.transfer_land(&owner, &land_id, &new_owner).unwrap();

    assert_eq!(registry_client.get_land(&land_id).unwrap().owner, new_owner);
    assert_eq!(nft_client.owner_of(&land_id).unwrap(), new_owner);
    assert_eq!(registry_client.get_lands_by_owner(&owner).contains(&land_id), false);
    assert_eq!(registry_client.get_lands_by_owner(&new_owner).contains(&land_id), true);
}

#[test]
fn test_transfer_pending_land_fails() {
    let env = Env::default();
    env.mock_all_auths();

    let (registry_client, _, _, _) = deploy_contracts(&env);
    let owner = Address::generate(&env);
    let new_owner = Address::generate(&env);

    let land_id = registry_client.register_land(
        &owner,
        &sample_location(),
        &100u64,
        &String::from_str(&env, "residential"),
    ).unwrap();

    let res = registry_client.try_transfer_land(&owner, &land_id, &new_owner);
    assert_eq!(
        res.err().unwrap(),
        Ok(soroban_sdk::Error::from_contract_error(
            LandRegistryError::LandNotApproved as u32
        ))
    );
}

// ─────────────────────────────────────────────
// Marketplace tests
// ─────────────────────────────────────────────

#[test]
fn test_create_and_cancel_listing() {
    let env = Env::default();
    env.mock_all_auths();

    let (registry_client, _, admin, _) = deploy_contracts(&env);
    let inspector = Address::generate(&env);
    let owner = Address::generate(&env);

    registry_client.add_inspector(&admin, &inspector).unwrap();
    let land_id = registry_client.register_land(
        &owner,
        &sample_location(),
        &100u64,
        &String::from_str(&env, "residential"),
    ).unwrap();

    registry_client.set_land_inspector(&admin, &land_id, &inspector).unwrap();
    registry_client.approve_land(&inspector, &land_id).unwrap();

    let listing_id = registry_client.create_listing(&owner, &land_id, &1_000_000i128).unwrap();
    assert_eq!(registry_client.get_active_listings().contains(&listing_id), true);

    registry_client.cancel_listing(&owner, &listing_id).unwrap();
    assert_eq!(registry_client.get_active_listings().contains(&listing_id), false);
    assert_eq!(
        registry_client.get_listing(&listing_id).unwrap().status,
        ListingStatus::Cancelled
    );
}

#[test]
fn test_buy_land_success() {
    let env = Env::default();
    env.mock_all_auths();

    let (registry_client, nft_client, admin, _) = deploy_contracts(&env);
    let inspector = Address::generate(&env);
    let owner = Address::generate(&env);
    let buyer = Address::generate(&env);

    let token_admin = soroban_sdk::token::StellarAssetContract::new(&env);
    let token_address = token_admin.address();
    registry_client.set_token(&admin, &token_address).unwrap();
    token_admin.mint(&buyer, &2_000_000i128);

    registry_client.add_inspector(&admin, &inspector).unwrap();
    let land_id = registry_client.register_land(
        &owner,
        &sample_location(),
        &100u64,
        &String::from_str(&env, "residential"),
    ).unwrap();

    registry_client.set_land_inspector(&admin, &land_id, &inspector).unwrap();
    registry_client.approve_land(&inspector, &land_id).unwrap();

    let listing_id = registry_client.create_listing(&owner, &land_id, &1_000_000i128).unwrap();

    registry_client.buy_land(&buyer, &listing_id).unwrap();

    assert_eq!(registry_client.get_land(&land_id).unwrap().owner, buyer);
    assert_eq!(nft_client.owner_of(&land_id).unwrap(), buyer);
    assert_eq!(
        registry_client.get_listing(&listing_id).unwrap().status,
        ListingStatus::Sold
    );
    assert_eq!(registry_client.get_active_listings().contains(&listing_id), false);
}

#[test]
fn test_cannot_buy_own_land() {
    let env = Env::default();
    env.mock_all_auths();

    let (registry_client, _, admin, _) = deploy_contracts(&env);
    let inspector = Address::generate(&env);
    let owner = Address::generate(&env);

    registry_client.add_inspector(&admin, &inspector).unwrap();
    let land_id = registry_client.register_land(
        &owner,
        &sample_location(),
        &100u64,
        &String::from_str(&env, "residential"),
    ).unwrap();

    registry_client.set_land_inspector(&admin, &land_id, &inspector).unwrap();
    registry_client.approve_land(&inspector, &land_id).unwrap();

    let listing_id = registry_client.create_listing(&owner, &land_id, &1_000_000i128).unwrap();

    let res = registry_client.try_buy_land(&owner, &listing_id);
    assert_eq!(
        res.err().unwrap(),
        Ok(soroban_sdk::Error::from_contract_error(
            LandRegistryError::CannotBuyOwnLand as u32
        ))
    );
}

// ─────────────────────────────────────────────
// User role tests
// ─────────────────────────────────────────────

#[test]
fn test_get_user_type() {
    let env = Env::default();
    env.mock_all_auths();

    let (registry_client, _, admin, _) = deploy_contracts(&env);
    let inspector = Address::generate(&env);
    let owner = Address::generate(&env);
    let unknown = Address::generate(&env);

    assert_eq!(
        registry_client.get_user_type(&admin),
        String::from_str(&env, "admin")
    );

    registry_client.add_inspector(&admin, &inspector).unwrap();
    assert_eq!(
        registry_client.get_user_type(&inspector),
        String::from_str(&env, "inspector")
    );

    let _land_id = registry_client.register_land(
        &owner,
        &sample_location(),
        &100u64,
        &String::from_str(&env, "residential"),
    ).unwrap();

    assert_eq!(
        registry_client.get_user_type(&owner),
        String::from_str(&env, "owner")
    );

    assert_eq!(
        registry_client.get_user_type(&unknown),
        String::from_str(&env, "none")
    );
}
