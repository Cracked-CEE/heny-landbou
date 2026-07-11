use soroban_sdk::{contract, contractimpl, Address, Env, String, Vec};

use crate::errors::LandRegistryError;
use crate::types::{Land, LandStatus, Listing, ListingStatus, Location, TransactionRecord};
use crate::land_nft::LandNftClient;
use crate::utils;

/// Storage keys used by the LandRegistry contract.
/// Persistent keys survive ledger upgrades; instance keys are scoped to the contract instance.
#[soroban_sdk::contracttype]
pub enum RegistryStorageKey {
    /// Contract admin address
    Admin,
    /// Address of the paired LandNFT contract
    NftContract,
    /// Total number of registered land parcels
    LandCount,
    /// Total number of marketplace listings
    ListingCount,

    /// Land parcel by ID: (land_id) -> Land
    Land(u64),
    /// Sequential registry of all land IDs (for get_all_lands): Vec<u64>
    AllLandIds,

    /// Ordered list of land IDs owned by an address: (owner) -> Vec<u64>
    OwnerLands(Address),
    /// Number of lands owned by an address (cached counter): (owner) -> u32
    OwnerLandCount(Address),

    /// Whether an address is a registered inspector: (inspector) -> bool
    IsInspector(Address),
    /// Ordered list of all registered inspector addresses: Vec<Address>
    AllInspectors,

    /// Inspector assigned to a specific land: (land_id) -> Address
    LandInspector(u64),
    /// Ordered list of land IDs assigned to an inspector: (inspector) -> Vec<u64>
    InspectorLands(Address),

    /// Whether a land has been approved: (land_id) -> bool
    LandApproved(u64),
    /// Ordered list of land IDs currently pending approval: Vec<u64>
    PendingApprovals,

    /// Transaction history for a land parcel: (land_id) -> Vec<TransactionRecord>
    LandTransactionHistory(u64),

    /// Marketplace listing by ID: (listing_id) -> Listing
    Listing(u64),
    /// Ordered list of currently active listing IDs: Vec<u64>
    ActiveListings,

    /// Native token contract address
    Token,
}

/// TerraLedger Land Registry contract.
///
/// The central registry for all land parcels on TerraLedger. It orchestrates the
/// full lifecycle of a land parcel: registration, inspector assignment and approval,
/// ownership transfer, and marketplace transactions.
///
/// All on-chain assets (land parcels) are mirrored as NFTs in the paired `LandNft`
/// contract. The registry is the sole authority for minting and locking those NFTs.
#[contract]
pub struct LandRegistry;

#[contractimpl]
impl LandRegistry {
    // =========================================================================
    // Constructor
    // =========================================================================

    /// Initialises the registry with an admin and the address of the paired NFT contract.
    pub fn initialize(
        env: Env,
        admin: Address,
        nft_contract: Address,
    ) -> Result<(), LandRegistryError> {
        if env.storage().instance().has(&RegistryStorageKey::Admin) {
            panic!("already initialised");
        }
        admin.require_auth();
        env.storage().instance().set(&RegistryStorageKey::Admin, &admin);
        env.storage().instance().set(&RegistryStorageKey::NftContract, &nft_contract);
        env.storage().instance().set(&RegistryStorageKey::LandCount, &0u64);
        env.storage().instance().set(&RegistryStorageKey::ListingCount, &0u64);
        env.storage().persistent().set(&RegistryStorageKey::AllLandIds, &Vec::<u64>::new(&env));
        env.storage().persistent().set(&RegistryStorageKey::AllInspectors, &Vec::<Address>::new(&env));
        env.storage().persistent().set(&RegistryStorageKey::PendingApprovals, &Vec::<u64>::new(&env));
        env.storage().persistent().set(&RegistryStorageKey::ActiveListings, &Vec::<u64>::new(&env));
        Ok(())
    }

    /// Sets the token address to be used for marketplace transactions.
    pub fn set_token(env: Env, caller: Address, token: Address) -> Result<(), LandRegistryError> {
        caller.require_auth();
        let admin: Address = env
            .storage()
            .instance()
            .get(&RegistryStorageKey::Admin)
            .ok_or(LandRegistryError::NotAdmin)?;
        if caller != admin {
            return Err(LandRegistryError::NotAdmin);
        }
        env.storage().instance().set(&RegistryStorageKey::Token, &token);
        Ok(())
    }

    // =========================================================================
    // Land Registration
    // =========================================================================

    /// Registers a new land parcel on TerraLedger and mints an NFT for it.
    pub fn register_land(
        env: Env,
        caller: Address,
        location: Location,
        area: u64,
        land_use: String,
    ) -> Result<u64, LandRegistryError> {
        caller.require_auth();
        if area == 0 {
            return Err(LandRegistryError::AreaNotZero);
        }

        let count: u64 = env
            .storage()
            .instance()
            .get(&RegistryStorageKey::LandCount)
            .unwrap_or(0);

        let land_id = utils::create_land_id(
            &env,
            &caller,
            location.latitude,
            location.longitude,
            count as u32,
        );

        if env.storage().persistent().has(&RegistryStorageKey::Land(land_id)) {
            return Err(LandRegistryError::LandAlreadyExists);
        }

        // Use current contract address as a placeholder until an inspector is assigned
        let placeholder_inspector = env.current_contract_address();

        let land = Land {
            land_id,
            owner: caller.clone(),
            location: location.clone(),
            area,
            land_use: land_use.clone(),
            status: LandStatus::Pending,
            last_transaction_timestamp: utils::current_timestamp(&env),
            inspector: placeholder_inspector,
        };

        env.storage()
            .persistent()
            .set(&RegistryStorageKey::Land(land_id), &land);

        let mut all_ids = env
            .storage()
            .persistent()
            .get::<_, Vec<u64>>(&RegistryStorageKey::AllLandIds)
            .unwrap_or_else(|| Vec::new(&env));
        all_ids.push_back(land_id);
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::AllLandIds, &all_ids);

        let mut owner_lands = env
            .storage()
            .persistent()
            .get::<_, Vec<u64>>(&RegistryStorageKey::OwnerLands(caller.clone()))
            .unwrap_or_else(|| Vec::new(&env));
        owner_lands.push_back(land_id);
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::OwnerLands(caller.clone()), &owner_lands);

        let owner_count: u32 = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::OwnerLandCount(caller.clone()))
            .unwrap_or(0);
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::OwnerLandCount(caller.clone()), &(owner_count + 1));

        let mut pending = env
            .storage()
            .persistent()
            .get::<_, Vec<u64>>(&RegistryStorageKey::PendingApprovals)
            .unwrap_or_else(|| Vec::new(&env));
        pending.push_back(land_id);
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::PendingApprovals, &pending);

        env.storage()
            .instance()
            .set(&RegistryStorageKey::LandCount, &(count + 1));

        // Cross-contract call: LandNft::mint
        let nft_contract: Address = env
            .storage()
            .instance()
            .get(&RegistryStorageKey::NftContract)
            .ok_or(LandRegistryError::MintNftFailed)?;
        let nft_client = LandNftClient::new(&env, &nft_contract);
        if nft_client.try_mint(&caller, &land_id).is_err() {
            return Err(LandRegistryError::MintNftFailed);
        }

        env.events().publish(
            ("land_registry", "LandRegistered"),
            (land_id, caller, location, area, land_use),
        );

        Ok(land_id)
    }

    // =========================================================================
    // Land Transfer
    // =========================================================================

    /// Transfers ownership of a land parcel to a new owner.
    pub fn transfer_land(
        env: Env,
        caller: Address,
        land_id: u64,
        new_owner: Address,
    ) -> Result<(), LandRegistryError> {
        caller.require_auth();
        if caller == new_owner {
            return Err(LandRegistryError::NotAuthorized);
        }

        let mut land: Land = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::Land(land_id))
            .ok_or(LandRegistryError::LandNotFound)?;

        if land.owner != caller {
            return Err(LandRegistryError::NotOwner);
        }

        if land.status != LandStatus::Approved {
            return Err(LandRegistryError::LandNotApproved);
        }

        let old_owner = land.owner.clone();
        let timestamp = utils::current_timestamp(&env);
        land.owner = new_owner.clone();
        land.last_transaction_timestamp = timestamp;

        // Remove land_id from old owner's list
        let mut old_owner_lands: Vec<u64> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::OwnerLands(old_owner.clone()))
            .unwrap_or_else(|| Vec::new(&env));
        if let Some(idx) = old_owner_lands.iter().position(|x| x == land_id) {
            old_owner_lands.remove(idx as u32);
        }
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::OwnerLands(old_owner.clone()), &old_owner_lands);

        let old_count: u32 = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::OwnerLandCount(old_owner.clone()))
            .unwrap_or(0);
        if old_count > 0 {
            env.storage()
                .persistent()
                .set(&RegistryStorageKey::OwnerLandCount(old_owner.clone()), &(old_count - 1));
        }

        // Add land_id to new owner's list
        let mut new_owner_lands: Vec<u64> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::OwnerLands(new_owner.clone()))
            .unwrap_or_else(|| Vec::new(&env));
        new_owner_lands.push_back(land_id);
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::OwnerLands(new_owner.clone()), &new_owner_lands);

        let new_count: u32 = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::OwnerLandCount(new_owner.clone()))
            .unwrap_or(0);
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::OwnerLandCount(new_owner.clone()), &(new_count + 1));

        // Append transaction record
        let mut history: Vec<TransactionRecord> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::LandTransactionHistory(land_id))
            .unwrap_or_else(|| Vec::new(&env));
        history.push_back(TransactionRecord {
            party: new_owner.clone(),
            timestamp,
        });
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::LandTransactionHistory(land_id), &history);

        // Persist updated Land
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::Land(land_id), &land);

        // Cross-contract call: LandNft::transfer
        let nft_contract: Address = env
            .storage()
            .instance()
            .get(&RegistryStorageKey::NftContract)
            .ok_or(LandRegistryError::TransferNftFailed)?;
        let nft_client = LandNftClient::new(&env, &nft_contract);
        if nft_client.try_transfer(&old_owner, &new_owner, &land_id).is_err() {
            return Err(LandRegistryError::TransferNftFailed);
        }

        env.events().publish(
            ("land_registry", "LandTransferred"),
            (land_id, old_owner, new_owner),
        );

        Ok(())
    }

    // =========================================================================
    // Land Queries
    // =========================================================================

    /// Returns the `Land` struct for the given `land_id`.
    pub fn get_land(env: Env, land_id: u64) -> Result<Land, LandRegistryError> {
        env.storage()
            .persistent()
            .get(&RegistryStorageKey::Land(land_id))
            .ok_or(LandRegistryError::LandNotFound)
    }

    /// Returns the total number of registered land parcels.
    pub fn get_land_count(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&RegistryStorageKey::LandCount)
            .unwrap_or(0)
    }

    /// Returns the list of land IDs owned by `owner`.
    pub fn get_lands_by_owner(env: Env, owner: Address) -> Vec<u64> {
        env.storage()
            .persistent()
            .get(&RegistryStorageKey::OwnerLands(owner))
            .unwrap_or_else(|| Vec::new(&env))
    }

    /// Returns the full list of all registered `Land` structs.
    pub fn get_all_lands(env: Env) -> Vec<Land> {
        let ids: Vec<u64> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::AllLandIds)
            .unwrap_or_else(|| Vec::new(&env));
        let mut lands = Vec::new(&env);
        for id in ids.iter() {
            if let Some(land) = env.storage().persistent().get::<_, Land>(&RegistryStorageKey::Land(id)) {
                lands.push_back(land);
            }
        }
        lands
    }

    // =========================================================================
    // Land Updates
    // =========================================================================

    /// Updates the mutable fields of a land parcel.
    pub fn update_land(
        env: Env,
        caller: Address,
        land_id: u64,
        area: u64,
        land_use: String,
        land_status: LandStatus,
    ) -> Result<(), LandRegistryError> {
        caller.require_auth();
        let mut land: Land = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::Land(land_id))
            .ok_or(LandRegistryError::LandNotFound)?;

        if land.owner != caller {
            return Err(LandRegistryError::NotOwner);
        }

        if area == 0 {
            return Err(LandRegistryError::AreaNotZero);
        }

        land.area = area;
        land.land_use = land_use.clone();
        land.status = land_status.clone();
        land.last_transaction_timestamp = utils::current_timestamp(&env);

        if land_status == LandStatus::Approved {
            env.storage()
                .persistent()
                .set(&RegistryStorageKey::LandApproved(land_id), &true);
            
            // Remove from PendingApprovals
            let mut pending: Vec<u64> = env
                .storage()
                .persistent()
                .get(&RegistryStorageKey::PendingApprovals)
                .unwrap_or_else(|| Vec::new(&env));
            if let Some(idx) = pending.iter().position(|x| x == land_id) {
                pending.remove(idx as u32);
                env.storage()
                    .persistent()
                    .set(&RegistryStorageKey::PendingApprovals, &pending);
            }
        } else {
            env.storage()
                .persistent()
                .remove(&RegistryStorageKey::LandApproved(land_id));

            let mut pending: Vec<u64> = env
                .storage()
                .persistent()
                .get(&RegistryStorageKey::PendingApprovals)
                .unwrap_or_else(|| Vec::new(&env));

            if land_status == LandStatus::Pending {
                if !pending.contains(&land_id) {
                    pending.push_back(land_id);
                    env.storage()
                        .persistent()
                        .set(&RegistryStorageKey::PendingApprovals, &pending);
                }
            } else if land_status == LandStatus::Rejected {
                if let Some(idx) = pending.iter().position(|x| x == land_id) {
                    pending.remove(idx as u32);
                    env.storage()
                        .persistent()
                        .set(&RegistryStorageKey::PendingApprovals, &pending);
                }
            }
        }

        env.storage()
            .persistent()
            .set(&RegistryStorageKey::Land(land_id), &land);

        env.events().publish(
            ("land_registry", "LandUpdated"),
            (land_id, land_use, area, land_status),
        );

        Ok(())
    }

    // =========================================================================
    // Inspector Approval Workflow
    // =========================================================================

    /// Approves a land parcel, changing its status to `LandStatus::Approved`.
    pub fn approve_land(
        env: Env,
        caller: Address,
        land_id: u64,
    ) -> Result<(), LandRegistryError> {
        caller.require_auth();
        let mut land: Land = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::Land(land_id))
            .ok_or(LandRegistryError::LandNotFound)?;

        let assigned_inspector: Address = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::LandInspector(land_id))
            .ok_or(LandRegistryError::NotInspector)?;

        if assigned_inspector != caller {
            return Err(LandRegistryError::NotInspector);
        }

        if land.status != LandStatus::Pending {
            return Err(LandRegistryError::LandNotPending);
        }

        land.status = LandStatus::Approved;
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::LandApproved(land_id), &true);

        // Remove from PendingApprovals
        let mut pending: Vec<u64> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::PendingApprovals)
            .unwrap_or_else(|| Vec::new(&env));
        if let Some(idx) = pending.iter().position(|x| x == land_id) {
            pending.remove(idx as u32);
            env.storage()
                .persistent()
                .set(&RegistryStorageKey::PendingApprovals, &pending);
        }

        // Cross-contract call: LandNft::unlock
        let nft_contract: Address = env
            .storage()
            .instance()
            .get(&RegistryStorageKey::NftContract)
            .ok_or(LandRegistryError::NotAuthorized)?;
        let nft_client = LandNftClient::new(&env, &nft_contract);
        if nft_client.try_unlock(&land_id).is_err() {
            return Err(LandRegistryError::NotAuthorized);
        }

        env.storage()
            .persistent()
            .set(&RegistryStorageKey::Land(land_id), &land);

        env.events().publish(("land_registry", "LandVerified"), land_id);

        Ok(())
    }

    /// Rejects a land parcel, changing its status to `LandStatus::Rejected`.
    pub fn reject_land(
        env: Env,
        caller: Address,
        land_id: u64,
    ) -> Result<(), LandRegistryError> {
        caller.require_auth();
        let mut land: Land = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::Land(land_id))
            .ok_or(LandRegistryError::LandNotFound)?;

        let assigned_inspector: Address = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::LandInspector(land_id))
            .ok_or(LandRegistryError::NotInspector)?;

        if assigned_inspector != caller {
            return Err(LandRegistryError::NotInspector);
        }

        if land.status != LandStatus::Pending {
            return Err(LandRegistryError::LandNotPending);
        }

        land.status = LandStatus::Rejected;

        // Remove from PendingApprovals
        let mut pending: Vec<u64> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::PendingApprovals)
            .unwrap_or_else(|| Vec::new(&env));
        if let Some(idx) = pending.iter().position(|x| x == land_id) {
            pending.remove(idx as u32);
            env.storage()
                .persistent()
                .set(&RegistryStorageKey::PendingApprovals, &pending);
        }

        env.storage()
            .persistent()
            .set(&RegistryStorageKey::Land(land_id), &land);

        env.events().publish(("land_registry", "LandVerified"), land_id);

        Ok(())
    }

    // =========================================================================
    // Inspector Queries
    // =========================================================================

    /// Returns whether `inspector` is a registered inspector.
    pub fn is_inspector(env: Env, inspector: Address) -> bool {
        env.storage()
            .persistent()
            .get::<_, bool>(&RegistryStorageKey::IsInspector(inspector))
            .unwrap_or(false)
    }

    /// Returns whether the given land parcel has been approved.
    pub fn is_land_approved(env: Env, land_id: u64) -> bool {
        env.storage()
            .persistent()
            .get::<_, bool>(&RegistryStorageKey::LandApproved(land_id))
            .unwrap_or(false)
    }

    /// Returns the list of land IDs currently awaiting inspector approval.
    pub fn get_pending_approvals(env: Env) -> Vec<u64> {
        env.storage()
            .persistent()
            .get::<_, Vec<u64>>(&RegistryStorageKey::PendingApprovals)
            .unwrap_or_else(|| Vec::new(&env))
    }

    /// Returns the current status of a land parcel.
    pub fn get_land_status(env: Env, land_id: u64) -> Result<LandStatus, LandRegistryError> {
        let land = Self::get_land(env, land_id)?;
        Ok(land.status)
    }

    // =========================================================================
    // Inspector Management
    // =========================================================================

    /// Assigns an inspector to a specific land parcel.
    pub fn set_land_inspector(
        env: Env,
        caller: Address,
        land_id: u64,
        inspector: Address,
    ) -> Result<(), LandRegistryError> {
        caller.require_auth();
        let admin: Address = env
            .storage()
            .instance()
            .get(&RegistryStorageKey::Admin)
            .ok_or(LandRegistryError::NotAdmin)?;
        if caller != admin {
            return Err(LandRegistryError::NotAdmin);
        }

        if !Self::is_inspector(env.clone(), inspector.clone()) {
            return Err(LandRegistryError::InspectorNotFound);
        }

        let mut land: Land = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::Land(land_id))
            .ok_or(LandRegistryError::LandNotFound)?;

        env.storage()
            .persistent()
            .set(&RegistryStorageKey::LandInspector(land_id), &inspector);

        let mut inspector_lands: Vec<u64> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::InspectorLands(inspector.clone()))
            .unwrap_or_else(|| Vec::new(&env));
        if !inspector_lands.contains(&land_id) {
            inspector_lands.push_back(land_id);
            env.storage()
                .persistent()
                .set(&RegistryStorageKey::InspectorLands(inspector.clone()), &inspector_lands);
        }

        land.inspector = inspector.clone();
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::Land(land_id), &land);

        env.events().publish(
            ("land_registry", "LandInspectorSet"),
            (land_id, inspector),
        );

        Ok(())
    }

    /// Returns the inspector assigned to a specific land parcel.
    pub fn get_land_inspector(env: Env, land_id: u64) -> Result<Address, LandRegistryError> {
        env.storage()
            .persistent()
            .get(&RegistryStorageKey::LandInspector(land_id))
            .ok_or(LandRegistryError::LandNotFound)
    }

    /// Registers a new inspector address.
    pub fn add_inspector(
        env: Env,
        caller: Address,
        inspector: Address,
    ) -> Result<(), LandRegistryError> {
        caller.require_auth();
        let admin: Address = env
            .storage()
            .instance()
            .get(&RegistryStorageKey::Admin)
            .ok_or(LandRegistryError::NotAdmin)?;
        if caller != admin {
            return Err(LandRegistryError::NotAdmin);
        }

        if Self::is_inspector(env.clone(), inspector.clone()) {
            return Err(LandRegistryError::InspectorAlreadyExists);
        }

        env.storage()
            .persistent()
            .set(&RegistryStorageKey::IsInspector(inspector.clone()), &true);

        let mut inspectors: Vec<Address> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::AllInspectors)
            .unwrap_or_else(|| Vec::new(&env));
        inspectors.push_back(inspector.clone());
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::AllInspectors, &inspectors);

        env.events().publish(("land_registry", "InspectorAdded"), inspector);

        Ok(())
    }

    /// Removes a registered inspector address.
    pub fn remove_inspector(
        env: Env,
        caller: Address,
        inspector: Address,
    ) -> Result<(), LandRegistryError> {
        caller.require_auth();
        let admin: Address = env
            .storage()
            .instance()
            .get(&RegistryStorageKey::Admin)
            .ok_or(LandRegistryError::NotAdmin)?;
        if caller != admin {
            return Err(LandRegistryError::NotAdmin);
        }

        if !Self::is_inspector(env.clone(), inspector.clone()) {
            return Err(LandRegistryError::InspectorNotFound);
        }

        env.storage()
            .persistent()
            .remove(&RegistryStorageKey::IsInspector(inspector.clone()));

        let mut inspectors: Vec<Address> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::AllInspectors)
            .unwrap_or_else(|| Vec::new(&env));
        if let Some(idx) = inspectors.iter().position(|x| x == inspector) {
            inspectors.remove(idx as u32);
            env.storage()
                .persistent()
                .set(&RegistryStorageKey::AllInspectors, &inspectors);
        }

        env.events().publish(("land_registry", "InspectorRemoved"), inspector);

        Ok(())
    }

    /// Returns all registered inspector addresses.
    pub fn get_all_inspectors(env: Env) -> Vec<Address> {
        env.storage()
            .persistent()
            .get(&RegistryStorageKey::AllInspectors)
            .unwrap_or_else(|| Vec::new(&env))
    }

    /// Returns all `Land` structs assigned to the given inspector.
    pub fn inspector_lands(env: Env, inspector: Address) -> Vec<Land> {
        let ids: Vec<u64> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::InspectorLands(inspector))
            .unwrap_or_else(|| Vec::new(&env));
        let mut lands = Vec::new(&env);
        for id in ids.iter() {
            if let Some(land) = env.storage().persistent().get::<_, Land>(&RegistryStorageKey::Land(id)) {
                lands.push_back(land);
            }
        }
        lands
    }

    // =========================================================================
    // Transaction History
    // =========================================================================

    /// Returns the ordered transaction history for a land parcel.
    pub fn get_land_transaction_history(
        env: Env,
        land_id: u64,
    ) -> Vec<TransactionRecord> {
        env.storage()
            .persistent()
            .get(&RegistryStorageKey::LandTransactionHistory(land_id))
            .unwrap_or_else(|| Vec::new(&env))
    }

    // =========================================================================
    // User Role
    // =========================================================================

    /// Determines the role of a given address on the platform.
    pub fn get_user_type(env: Env, user_address: Address) -> String {
        let admin: Option<Address> = env.storage().instance().get(&RegistryStorageKey::Admin);
        if let Some(admin_addr) = admin {
            if admin_addr == user_address {
                return String::from_str(&env, "admin");
            }
        }

        if Self::is_inspector(env.clone(), user_address.clone()) {
            return String::from_str(&env, "inspector");
        }

        let owner_count: u32 = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::OwnerLandCount(user_address.clone()))
            .unwrap_or(0);
        if owner_count > 0 {
            return String::from_str(&env, "owner");
        }

        String::from_str(&env, "none")
    }

    // =========================================================================
    // Marketplace
    // =========================================================================

    /// Creates a new marketplace listing for an approved land parcel.
    pub fn create_listing(
        env: Env,
        caller: Address,
        land_id: u64,
        price: i128,
    ) -> Result<u64, LandRegistryError> {
        caller.require_auth();
        let land: Land = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::Land(land_id))
            .ok_or(LandRegistryError::LandNotFound)?;

        if land.owner != caller {
            return Err(LandRegistryError::NotOwner);
        }

        if land.status != LandStatus::Approved {
            return Err(LandRegistryError::LandNotApproved);
        }

        if price <= 0 {
            return Err(LandRegistryError::InvalidPrice);
        }

        let count: u64 = env
            .storage()
            .instance()
            .get(&RegistryStorageKey::ListingCount)
            .unwrap_or(0);
        let listing_id = count + 1;

        let timestamp = utils::current_timestamp(&env);
        let listing = Listing {
            listing_id,
            land_id,
            seller: caller.clone(),
            price,
            status: ListingStatus::Active,
            created_at: timestamp,
            updated_at: timestamp,
        };

        env.storage()
            .persistent()
            .set(&RegistryStorageKey::Listing(listing_id), &listing);

        let mut active: Vec<u64> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::ActiveListings)
            .unwrap_or_else(|| Vec::new(&env));
        active.push_back(listing_id);
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::ActiveListings, &active);

        env.storage()
            .instance()
            .set(&RegistryStorageKey::ListingCount, &listing_id);

        env.events().publish(
            ("land_registry", "ListingCreated"),
            (listing_id, land_id, caller, price),
        );

        Ok(listing_id)
    }

    /// Cancels an active marketplace listing.
    pub fn cancel_listing(
        env: Env,
        caller: Address,
        listing_id: u64,
    ) -> Result<(), LandRegistryError> {
        caller.require_auth();
        let mut listing: Listing = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::Listing(listing_id))
            .ok_or(LandRegistryError::ListingNotFound)?;

        if listing.seller != caller {
            return Err(LandRegistryError::NotSeller);
        }

        if listing.status != ListingStatus::Active {
            return Err(LandRegistryError::ListingNotActive);
        }

        listing.status = ListingStatus::Cancelled;
        listing.updated_at = utils::current_timestamp(&env);

        env.storage()
            .persistent()
            .set(&RegistryStorageKey::Listing(listing_id), &listing);

        let mut active: Vec<u64> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::ActiveListings)
            .unwrap_or_else(|| Vec::new(&env));
        if let Some(idx) = active.iter().position(|x| x == listing_id) {
            active.remove(idx as u32);
            env.storage()
                .persistent()
                .set(&RegistryStorageKey::ActiveListings, &active);
        }

        env.events().publish(("land_registry", "ListingCancelled"), listing_id);

        Ok(())
    }

    /// Updates the price of an active marketplace listing.
    pub fn update_listing_price(
        env: Env,
        caller: Address,
        listing_id: u64,
        new_price: i128,
    ) -> Result<(), LandRegistryError> {
        caller.require_auth();
        let mut listing: Listing = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::Listing(listing_id))
            .ok_or(LandRegistryError::ListingNotFound)?;

        if listing.seller != caller {
            return Err(LandRegistryError::NotSeller);
        }

        if listing.status != ListingStatus::Active {
            return Err(LandRegistryError::ListingNotActive);
        }

        if new_price <= 0 {
            return Err(LandRegistryError::InvalidPrice);
        }

        let old_price = listing.price;
        listing.price = new_price;
        listing.updated_at = utils::current_timestamp(&env);

        env.storage()
            .persistent()
            .set(&RegistryStorageKey::Listing(listing_id), &listing);

        env.events().publish(
            ("land_registry", "ListingPriceUpdated"),
            (listing_id, old_price, new_price),
        );

        Ok(())
    }

    /// Purchases a land parcel from an active marketplace listing.
    pub fn buy_land(
        env: Env,
        buyer: Address,
        listing_id: u64,
    ) -> Result<(), LandRegistryError> {
        buyer.require_auth();
        let mut listing: Listing = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::Listing(listing_id))
            .ok_or(LandRegistryError::ListingNotFound)?;

        if listing.status != ListingStatus::Active {
            return Err(LandRegistryError::ListingNotActive);
        }

        if buyer == listing.seller {
            return Err(LandRegistryError::CannotBuyOwnLand);
        }

        let token_address: Address = env
            .storage()
            .instance()
            .get(&RegistryStorageKey::Token)
            .ok_or(LandRegistryError::NotAuthorized)?;

        let token_client = soroban_sdk::token::Client::new(&env, &token_address);
        if token_client.balance(&buyer) < listing.price {
            return Err(LandRegistryError::InsufficientPayment);
        }
        token_client.transfer(&buyer, &listing.seller, &listing.price);

        let timestamp = utils::current_timestamp(&env);
        listing.status = ListingStatus::Sold;
        listing.updated_at = timestamp;

        let mut land: Land = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::Land(listing.land_id))
            .ok_or(LandRegistryError::LandNotFound)?;

        let seller = land.owner.clone();
        land.owner = buyer.clone();
        land.last_transaction_timestamp = timestamp;

        // Update OwnerLands and OwnerLandCount for both seller and buyer
        let mut seller_lands: Vec<u64> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::OwnerLands(seller.clone()))
            .unwrap_or_else(|| Vec::new(&env));
        if let Some(idx) = seller_lands.iter().position(|x| x == listing.land_id) {
            seller_lands.remove(idx as u32);
        }
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::OwnerLands(seller.clone()), &seller_lands);

        let seller_count: u32 = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::OwnerLandCount(seller.clone()))
            .unwrap_or(0);
        if seller_count > 0 {
            env.storage()
                .persistent()
                .set(&RegistryStorageKey::OwnerLandCount(seller.clone()), &(seller_count - 1));
        }

        let mut buyer_lands: Vec<u64> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::OwnerLands(buyer.clone()))
            .unwrap_or_else(|| Vec::new(&env));
        buyer_lands.push_back(listing.land_id);
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::OwnerLands(buyer.clone()), &buyer_lands);

        let buyer_count: u32 = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::OwnerLandCount(buyer.clone()))
            .unwrap_or(0);
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::OwnerLandCount(buyer.clone()), &(buyer_count + 1));

        // Append to history
        let mut history: Vec<TransactionRecord> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::LandTransactionHistory(listing.land_id))
            .unwrap_or_else(|| Vec::new(&env));
        history.push_back(TransactionRecord {
            party: buyer.clone(),
            timestamp,
        });
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::LandTransactionHistory(listing.land_id), &history);

        // Cross-contract call: LandNft::transfer
        let nft_contract: Address = env
            .storage()
            .instance()
            .get(&RegistryStorageKey::NftContract)
            .ok_or(LandRegistryError::TransferNftFailed)?;
        let nft_client = LandNftClient::new(&env, &nft_contract);
        if nft_client.try_transfer(&seller, &buyer, &listing.land_id).is_err() {
            return Err(LandRegistryError::TransferNftFailed);
        }

        // Remove from ActiveListings
        let mut active: Vec<u64> = env
            .storage()
            .persistent()
            .get(&RegistryStorageKey::ActiveListings)
            .unwrap_or_else(|| Vec::new(&env));
        if let Some(idx) = active.iter().position(|x| x == listing_id) {
            active.remove(idx as u32);
            env.storage()
                .persistent()
                .set(&RegistryStorageKey::ActiveListings, &active);
        }

        // Persist
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::Listing(listing_id), &listing);
        env.storage()
            .persistent()
            .set(&RegistryStorageKey::Land(listing.land_id), &land);

        env.events().publish(
            ("land_registry", "LandSold"),
            (listing_id, listing.land_id, seller, buyer, listing.price),
        );

        Ok(())
    }

    /// Returns the `Listing` struct for the given `listing_id`.
    pub fn get_listing(env: Env, listing_id: u64) -> Result<Listing, LandRegistryError> {
        env.storage()
            .persistent()
            .get(&RegistryStorageKey::Listing(listing_id))
            .ok_or(LandRegistryError::ListingNotFound)
    }

    /// Returns the list of currently active listing IDs.
    pub fn get_active_listings(env: Env) -> Vec<u64> {
        env.storage()
            .persistent()
            .get(&RegistryStorageKey::ActiveListings)
            .unwrap_or_else(|| Vec::new(&env))
    }

    // =========================================================================
    // Admin / Upgrade
    // =========================================================================

    /// Upgrades the contract to a new Wasm hash (Soroban contract upgrade mechanism).
    pub fn upgrade(
        env: Env,
        caller: Address,
        new_hash: soroban_sdk::BytesN<32>,
    ) -> Result<(), LandRegistryError> {
        caller.require_auth();
        let admin: Address = env
            .storage()
            .instance()
            .get(&RegistryStorageKey::Admin)
            .ok_or(LandRegistryError::NotAdmin)?;
        if caller != admin {
            return Err(LandRegistryError::NotAdmin);
        }
        env.deployer().update_current_contract_wasm(new_hash);
        Ok(())
    }
}
