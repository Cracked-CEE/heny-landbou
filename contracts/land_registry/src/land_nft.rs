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
    pub fn initialize(
        env: Env,
        admin: Address,
        registry_contract: Address,
    ) -> Result<(), LandNftError> {
        if env.storage().instance().has(&NftStorageKey::Admin) {
            panic!("already initialised");
        }
        admin.require_auth();
        env.storage().instance().set(&NftStorageKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&NftStorageKey::RegistryContract, &registry_contract);
        env.storage()
            .instance()
            .set(&NftStorageKey::BaseUri, &String::from_str(&env, ""));
        Ok(())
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
    pub fn mint(env: Env, to: Address, token_id: u64) -> Result<(), LandNftError> {
        let registry: Address = env
            .storage()
            .instance()
            .get(&NftStorageKey::RegistryContract)
            .unwrap();
        registry.require_auth();

        if env
            .storage()
            .persistent()
            .has(&NftStorageKey::TokenOwner(token_id))
        {
            return Err(LandNftError::TokenAlreadyExists);
        }

        env.storage()
            .persistent()
            .set(&NftStorageKey::TokenOwner(token_id), &to);
        env.storage()
            .persistent()
            .set(&NftStorageKey::TokenLocked(token_id), &true);
        env.events().publish(("land_nft", "Locked"), token_id);

        Ok(())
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
    pub fn transfer(
        env: Env,
        from: Address,
        to: Address,
        token_id: u64,
    ) -> Result<(), LandNftError> {
        let owner: Address = env
            .storage()
            .persistent()
            .get(&NftStorageKey::TokenOwner(token_id))
            .ok_or(LandNftError::TokenNotFound)?;
        if owner != from {
            return Err(LandNftError::NotTokenOwner);
        }

        let locked: bool = env
            .storage()
            .persistent()
            .get(&NftStorageKey::TokenLocked(token_id))
            .unwrap_or(false);
        if locked {
            return Err(LandNftError::TokenLocked);
        }

        from.require_auth();
        env.storage()
            .persistent()
            .set(&NftStorageKey::TokenOwner(token_id), &to);
        env.events()
            .publish(("land_nft", "Transfer"), (from, to, token_id));

        Ok(())
    }

    // -------------------------------------------------------------------------
    // Locking / Unlocking
    // -------------------------------------------------------------------------

    /// Locks a token, preventing transfers. Called by the registry when land
    /// enters Pending status (e.g., during an ownership transfer or dispute).
    ///
    /// Only callable by the registered LandRegistry contract.
    pub fn lock(env: Env, token_id: u64) -> Result<(), LandNftError> {
        let registry: Address = env
            .storage()
            .instance()
            .get(&NftStorageKey::RegistryContract)
            .unwrap();
        registry.require_auth();

        if !env
            .storage()
            .persistent()
            .has(&NftStorageKey::TokenOwner(token_id))
        {
            return Err(LandNftError::TokenNotFound);
        }

        env.storage()
            .persistent()
            .set(&NftStorageKey::TokenLocked(token_id), &true);
        env.events().publish(("land_nft", "Locked"), token_id);

        Ok(())
    }

    /// Unlocks a token, allowing transfers. Called by the registry when land
    /// receives Approved status from an inspector.
    ///
    /// Only callable by the registered LandRegistry contract.
    pub fn unlock(env: Env, token_id: u64) -> Result<(), LandNftError> {
        let registry: Address = env
            .storage()
            .instance()
            .get(&NftStorageKey::RegistryContract)
            .unwrap();
        registry.require_auth();

        if !env
            .storage()
            .persistent()
            .has(&NftStorageKey::TokenOwner(token_id))
        {
            return Err(LandNftError::TokenNotFound);
        }

        env.storage()
            .persistent()
            .set(&NftStorageKey::TokenLocked(token_id), &false);
        env.events().publish(("land_nft", "Unlocked"), token_id);

        Ok(())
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
    pub fn set_base_uri(
        env: Env,
        new_base_uri: String,
        updater: Address,
    ) -> Result<(), LandNftError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&NftStorageKey::Admin)
            .unwrap();
        if updater != admin {
            return Err(LandNftError::NotAdmin);
        }
        updater.require_auth();

        env.storage()
            .instance()
            .set(&NftStorageKey::BaseUri, &new_base_uri);
        env.events()
            .publish(("land_nft", "BaseURIUpdated"), (updater, new_base_uri));

        Ok(())
    }

    // -------------------------------------------------------------------------
    // View functions
    // -------------------------------------------------------------------------

    /// Returns the Stellar address of the token owner.
    pub fn owner_of(env: Env, token_id: u64) -> Result<Address, LandNftError> {
        env.storage()
            .persistent()
            .get(&NftStorageKey::TokenOwner(token_id))
            .ok_or(LandNftError::TokenNotFound)
    }

    /// Returns whether the given token is currently locked.
    pub fn is_locked(env: Env, token_id: u64) -> bool {
        env.storage()
            .persistent()
            .get(&NftStorageKey::TokenLocked(token_id))
            .unwrap_or(false)
    }

    /// Returns the current base URI for token metadata.
    pub fn base_uri(env: Env) -> String {
        env.storage().instance().get(&NftStorageKey::BaseUri).unwrap()
    }
}
