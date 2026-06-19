use soroban_sdk::{contracttype, Address, String};

/// Represents the verification status of a land parcel
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LandStatus {
    /// Awaiting inspector verification
    Pending,
    /// Verified and approved by an inspector
    Approved,
    /// Verification rejected by an inspector
    Rejected,
}

/// Represents the status of a marketplace listing
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ListingStatus {
    /// Listing is open for purchase
    Active,
    /// Land has been sold
    Sold,
    /// Listing was cancelled by the seller
    Cancelled,
}

/// Geographic coordinates of a land parcel
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Location {
    /// Latitude as a fixed-point integer (multiply by 1_000_000 for precision)
    pub latitude: i64,
    /// Longitude as a fixed-point integer (multiply by 1_000_000 for precision)
    pub longitude: i64,
}

/// Represents a land parcel with its properties and metadata
#[contracttype]
#[derive(Clone, Debug)]
pub struct Land {
    /// Unique identifier for the land parcel
    pub land_id: u64,
    /// Stellar address of the current land owner
    pub owner: Address,
    /// Geographic coordinates of the land
    pub location: Location,
    /// Size of the land parcel (in square metres)
    pub area: u64,
    /// Designated purpose or usage of the land (e.g., "residential", "commercial")
    pub land_use: String,
    /// Current verification status
    pub status: LandStatus,
    /// Ledger timestamp of the most recent transaction
    pub last_transaction_timestamp: u64,
    /// Stellar address of the assigned inspector
    pub inspector: Address,
}

/// Represents a land listing in the marketplace
#[contracttype]
#[derive(Clone, Debug)]
pub struct Listing {
    /// Unique identifier for the listing
    pub listing_id: u64,
    /// Land parcel being sold
    pub land_id: u64,
    /// Seller's Stellar address
    pub seller: Address,
    /// Asking price in stroops (1 XLM = 10_000_000 stroops)
    pub price: i128,
    /// Current listing status
    pub status: ListingStatus,
    /// Ledger timestamp when the listing was created
    pub created_at: u64,
    /// Ledger timestamp of the last update
    pub updated_at: u64,
}

/// Represents a historical transaction record for a land parcel
#[contracttype]
#[derive(Clone, Debug)]
pub struct TransactionRecord {
    /// The address involved in this transaction
    pub party: Address,
    /// Ledger timestamp of the transaction
    pub timestamp: u64,
}
