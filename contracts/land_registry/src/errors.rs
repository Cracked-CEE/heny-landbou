use soroban_sdk::contracterror;

/// Error codes for the TerraLedger Land Registry contract.
/// All errors map to a u32 code that is returned in transaction results.
#[contracterror]
#[derive(Clone, Debug, Eq, PartialEq, Copy)]
#[repr(u32)]
pub enum LandRegistryError {
    // --- Authorization errors ---
    /// Caller is not the land owner
    NotOwner = 1,
    /// Caller is not a registered inspector
    NotInspector = 2,
    /// Caller is not the contract admin
    NotAdmin = 3,
    /// Caller is not authorized to perform this action
    NotAuthorized = 4,

    // --- Land state errors ---
    /// Land parcel with the given ID does not exist
    LandNotFound = 10,
    /// Land area must be greater than zero
    AreaNotZero = 11,
    /// Land is not in Pending status; cannot approve or reject
    LandNotPending = 12,
    /// Land is not in Approved status; cannot be listed or transferred
    LandNotApproved = 13,
    /// Land has already been registered
    LandAlreadyExists = 14,

    // --- Inspector errors ---
    /// Inspector address is already registered
    InspectorAlreadyExists = 20,
    /// Inspector address is not registered
    InspectorNotFound = 21,

    // --- Listing / marketplace errors ---
    /// Listing with the given ID does not exist
    ListingNotFound = 30,
    /// Listing is not in Active status
    ListingNotActive = 31,
    /// Buyer cannot purchase their own land
    CannotBuyOwnLand = 32,
    /// Payment is insufficient for the listing price
    InsufficientPayment = 33,
    /// Only the listing seller can cancel or update this listing
    NotSeller = 34,
    /// Price must be greater than zero
    InvalidPrice = 35,

    // --- NFT errors ---
    /// Failed to mint the NFT representation of the land parcel
    MintNftFailed = 40,
    /// Failed to transfer the NFT during a land transfer
    TransferNftFailed = 41,
    /// Only the land registry contract can lock or unlock NFTs
    NftLockUnauthorized = 42,

    // --- Input validation errors ---
    /// Provided address is the zero address or otherwise invalid
    InvalidAddress = 50,
    /// Provided string argument is empty or too long
    InvalidString = 51,
}

/// Error codes for the TerraLedger Land NFT contract.
#[contracterror]
#[derive(Clone, Debug, Eq, PartialEq, Copy)]
#[repr(u32)]
pub enum LandNftError {
    /// Only the owner of a token can initiate a transfer
    NotTokenOwner = 1,
    /// Token is locked and cannot be transferred (pending approval)
    TokenLocked = 2,
    /// Token with the given ID does not exist
    TokenNotFound = 3,
    /// Only the land registry contract can call mint/lock/unlock
    NotRegistryContract = 4,
    /// Token has already been minted
    TokenAlreadyExists = 5,
    /// Only the contract admin can update the base URI
    NotAdmin = 6,
}
