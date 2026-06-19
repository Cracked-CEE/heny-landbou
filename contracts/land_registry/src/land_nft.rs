use soroban_sdk::{contract, contractimpl, Address, Env, String};

use crate::errors::LandNftError;

/// Storage keys used by the LandNFT contract
#[soroban_sdk::contracttype]
pub enum NftStorageKey {
    /// Admin address — the only account that may update the base URI
    Admin,
    /// Address of the LandRegistry contract — the only account that may mint/lock/unlock
    RegistryContract,
    /// Base URI prefix for token metadata (base_uri + token_id = full metadata URL)
    BaseUri,
    /// Owner of a specific token: (token_id) -> Address
    TokenOwner(u64),
    /// Whether a token is currently locked: (token_id) -> bool
    TokenLocked(u64),
}

/// TerraLedger Land NFT contract.
///
/// Each approved land parcel is represented as a non-fungible token.
/// The LandRegistry contract is the sole authority for minting and locking/unlocking tokens.
/// Token transfers are only permitted when the token is in the unlocked state.
#[contract]
pub struct LandNft;

#[contractimpl]
impl LandNft {
    // -------------------------------------------------------------------------
    // Constructor
    // -------------------------------------------------------------------------

    /// Initialises the contract by setting the admin and the registry contract address.
    ///
    /// # Implementation TODO
    /// - Require that this function has not been called before (check for existing Admin key).
    /// - Store `admin` under `NftStorageKey::Admin`.
    /// - Store `registry_contract` under `NftStorageKey::RegistryContract`.
    /// - Store a default empty base URI under `NftStorageKey::BaseUri`.
    pub fn initialize(
        env: Env,
        admin: Address,
        registry_contract: Address,
    ) -> Result<(), LandNftError> {
        // TODO: implement initialisation
        // 1. Check: env.storage().instance().has(&NftStorageKey::Admin) -> panic if already set
        // 2. admin.require_auth();
        // 3. env.storage().instance().set(&NftStorageKey::Admin, &admin);
        // 4. env.storage().instance().set(&NftStorageKey::RegistryContract, &registry_contract);
        // 5. env.storage().instance().set(&NftStorageKey::BaseUri, &String::from_str(&env, ""));
        let _ = (env, admin, registry_contract);
        todo!("Implement LandNft::initialize")
    }

    // -------------------------------------------------------------------------
    // Minting
    // -------------------------------------------------------------------------

    /// Mints a new NFT representing a land parcel and assigns it to `to`.
    ///
    /// Only callable by the registered LandRegistry contract.
    ///
    /// # Arguments
    /// * `to`       — Stellar address that will own the new token
    /// * `token_id` — Unique identifier matching the land's `land_id`
    ///
    /// # Implementation TODO
    /// - Require the caller to be `NftStorageKey::RegistryContract` (read from storage, call
    ///   `registry_contract.require_auth()`).
    /// - Ensure `NftStorageKey::TokenOwner(token_id)` does not already exist
    ///   (return `LandNftError::TokenAlreadyExists` if it does).
    /// - Store `to` under `NftStorageKey::TokenOwner(token_id)`.
    /// - Set `NftStorageKey::TokenLocked(token_id)` to `true` so that the token is locked
    ///   while the land awaits inspector approval.
    /// - Emit a `Locked` event: `env.events().publish(("land_nft", "Locked"), token_id)`.
    pub fn mint(env: Env, to: Address, token_id: u64) -> Result<(), LandNftError> {
        // TODO: implement mint
        // 1. let registry: Address = env.storage().instance().get(&NftStorageKey::RegistryContract).unwrap();
        //    registry.require_auth();
        // 2. if env.storage().persistent().has(&NftStorageKey::TokenOwner(token_id)) {
        //        return Err(LandNftError::TokenAlreadyExists);
        //    }
        // 3. env.storage().persistent().set(&NftStorageKey::TokenOwner(token_id), &to);
        // 4. env.storage().persistent().set(&NftStorageKey::TokenLocked(token_id), &true);
        // 5. env.events().publish(("land_nft", "Locked"), token_id);
        let _ = (env, to, token_id);
        todo!("Implement LandNft::mint")
    }

    // -------------------------------------------------------------------------
    // Transfer
    // -------------------------------------------------------------------------

    /// Transfers ownership of a land NFT from `from` to `to`.
    ///
    /// The token must be in the unlocked state. Only callable by the registry contract
    /// or by the current token owner.
    ///
    /// # Arguments
    /// * `from`     — Current owner's Stellar address
    /// * `to`       — Recipient's Stellar address
    /// * `token_id` — Token to transfer
    ///
    /// # Implementation TODO
    /// - Look up `NftStorageKey::TokenOwner(token_id)`; return `LandNftError::TokenNotFound`
    ///   if absent.
    /// - Verify that the stored owner equals `from`; return `LandNftError::NotTokenOwner` if not.
    /// - Check `NftStorageKey::TokenLocked(token_id)`; return `LandNftError::TokenLocked`
    ///   if `true`.
    /// - Require auth from either the registry contract or `from`.
    /// - Update `NftStorageKey::TokenOwner(token_id)` to `to`.
    /// - Emit a transfer event: `env.events().publish(("land_nft", "Transfer"), (from, to, token_id))`.
    pub fn transfer(
        env: Env,
        from: Address,
        to: Address,
        token_id: u64,
    ) -> Result<(), LandNftError> {
        // TODO: implement transfer
        // 1. let owner = env.storage().persistent().get::<_, Address>(&NftStorageKey::TokenOwner(token_id))
        //        .ok_or(LandNftError::TokenNotFound)?;
        // 2. if owner != from { return Err(LandNftError::NotTokenOwner); }
        // 3. let locked = env.storage().persistent().get::<_, bool>(&NftStorageKey::TokenLocked(token_id))
        //        .unwrap_or(false);
        //    if locked { return Err(LandNftError::TokenLocked); }
        // 4. from.require_auth();
        // 5. env.storage().persistent().set(&NftStorageKey::TokenOwner(token_id), &to);
        // 6. env.events().publish(("land_nft", "Transfer"), (from, to, token_id));
        let _ = (env, from, to, token_id);
        todo!("Implement LandNft::transfer")
    }

    // -------------------------------------------------------------------------
    // Locking / Unlocking
    // -------------------------------------------------------------------------

    /// Locks a token, preventing transfers. Called by the registry when land
    /// enters Pending status (e.g., during an ownership transfer or dispute).
    ///
    /// Only callable by the registered LandRegistry contract.
    ///
    /// # Implementation TODO
    /// - Verify caller is registry contract (require_auth).
    /// - Verify token exists; return `LandNftError::TokenNotFound` if absent.
    /// - Set `NftStorageKey::TokenLocked(token_id)` to `true`.
    /// - Emit: `env.events().publish(("land_nft", "Locked"), token_id)`.
    pub fn lock(env: Env, token_id: u64) -> Result<(), LandNftError> {
        // TODO: implement lock
        // 1. let registry: Address = env.storage().instance().get(&NftStorageKey::RegistryContract).unwrap();
        //    registry.require_auth();
        // 2. if !env.storage().persistent().has(&NftStorageKey::TokenOwner(token_id)) {
        //        return Err(LandNftError::TokenNotFound);
        //    }
        // 3. env.storage().persistent().set(&NftStorageKey::TokenLocked(token_id), &true);
        // 4. env.events().publish(("land_nft", "Locked"), token_id);
        let _ = (env, token_id);
        todo!("Implement LandNft::lock")
    }

    /// Unlocks a token, allowing transfers. Called by the registry when land
    /// receives Approved status from an inspector.
    ///
    /// Only callable by the registered LandRegistry contract.
    ///
    /// # Implementation TODO
    /// - Verify caller is registry contract (require_auth).
    /// - Verify token exists; return `LandNftError::TokenNotFound` if absent.
    /// - Set `NftStorageKey::TokenLocked(token_id)` to `false`.
    /// - Emit: `env.events().publish(("land_nft", "Unlocked"), token_id)`.
    pub fn unlock(env: Env, token_id: u64) -> Result<(), LandNftError> {
        // TODO: implement unlock
        // 1. let registry: Address = env.storage().instance().get(&NftStorageKey::RegistryContract).unwrap();
        //    registry.require_auth();
        // 2. if !env.storage().persistent().has(&NftStorageKey::TokenOwner(token_id)) {
        //        return Err(LandNftError::TokenNotFound);
        //    }
        // 3. env.storage().persistent().set(&NftStorageKey::TokenLocked(token_id), &false);
        // 4. env.events().publish(("land_nft", "Unlocked"), token_id);
        let _ = (env, token_id);
        todo!("Implement LandNft::unlock")
    }

    // -------------------------------------------------------------------------
    // Metadata
    // -------------------------------------------------------------------------

    /// Updates the base URI used to construct token metadata URLs.
    ///
    /// The full metadata URI for a token is `base_uri + token_id.to_string()`.
    ///
    /// Only callable by the contract admin.
    ///
    /// # Arguments
    /// * `new_base_uri` — New URI prefix (e.g., "ipfs://bafybei.../")
    /// * `updater`      — Address of the admin initiating the update
    ///
    /// # Implementation TODO
    /// - Read `NftStorageKey::Admin`; require that `updater` equals the admin.
    /// - Call `updater.require_auth()`.
    /// - Store `new_base_uri` under `NftStorageKey::BaseUri`.
    /// - Emit: `env.events().publish(("land_nft", "BaseURIUpdated"), (updater, new_base_uri))`.
    pub fn set_base_uri(
        env: Env,
        new_base_uri: String,
        updater: Address,
    ) -> Result<(), LandNftError> {
        // TODO: implement set_base_uri
        // 1. let admin: Address = env.storage().instance().get(&NftStorageKey::Admin).unwrap();
        //    if updater != admin { return Err(LandNftError::NotAdmin); }
        //    updater.require_auth();
        // 2. env.storage().instance().set(&NftStorageKey::BaseUri, &new_base_uri);
        // 3. env.events().publish(("land_nft", "BaseURIUpdated"), (updater, new_base_uri));
        let _ = (env, new_base_uri, updater);
        todo!("Implement LandNft::set_base_uri")
    }

    // -------------------------------------------------------------------------
    // View functions
    // -------------------------------------------------------------------------

    /// Returns the Stellar address of the token owner.
    ///
    /// # Implementation TODO
    /// - Read `NftStorageKey::TokenOwner(token_id)` from persistent storage.
    /// - Return `Err(LandNftError::TokenNotFound)` if the key is absent.
    pub fn owner_of(env: Env, token_id: u64) -> Result<Address, LandNftError> {
        // TODO: implement owner_of
        // env.storage().persistent().get::<_, Address>(&NftStorageKey::TokenOwner(token_id))
        //     .ok_or(LandNftError::TokenNotFound)
        let _ = (env, token_id);
        todo!("Implement LandNft::owner_of")
    }

    /// Returns whether the given token is currently locked.
    ///
    /// # Implementation TODO
    /// - Read `NftStorageKey::TokenLocked(token_id)` from persistent storage.
    /// - Return `false` if the key is absent (unlocked by default for non-existent tokens).
    pub fn is_locked(env: Env, token_id: u64) -> bool {
        // TODO: implement is_locked
        // env.storage().persistent().get::<_, bool>(&NftStorageKey::TokenLocked(token_id))
        //     .unwrap_or(false)
        let _ = (env, token_id);
        todo!("Implement LandNft::is_locked")
    }

    /// Returns the current base URI for token metadata.
    ///
    /// # Implementation TODO
    /// - Read `NftStorageKey::BaseUri` from instance storage and return it.
    pub fn base_uri(env: Env) -> String {
        // TODO: implement base_uri
        // env.storage().instance().get(&NftStorageKey::BaseUri).unwrap()
        let _ = env;
        todo!("Implement LandNft::base_uri")
    }
}
