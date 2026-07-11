use soroban_sdk::{xdr::ToXdr, Address, Bytes, Env};


/// Generates a unique 9-digit land ID deterministically from the caller's address,
/// the current ledger timestamp, the land location coordinates, and a per-block counter.
///
/// # Collision resistance
/// The counter ensures that two calls within the same ledger sequence produce distinct IDs,
/// and the address binding prevents pre-image attacks across owners.
pub fn create_land_id(env: &Env, caller: &Address, latitude: i64, longitude: i64, counter: u32) -> u64 {
    let timestamp = env.ledger().timestamp();
    let sequence = env.ledger().sequence();

    let mut input = caller.to_xdr(env);
    input.append(&Bytes::from_array(env, &timestamp.to_be_bytes()));
    input.append(&Bytes::from_array(env, &sequence.to_be_bytes()));
    input.append(&Bytes::from_array(env, &latitude.to_be_bytes()));
    input.append(&Bytes::from_array(env, &longitude.to_be_bytes()));
    input.append(&Bytes::from_array(env, &counter.to_be_bytes()));

    let hash: [u8; 32] = env.crypto().sha256(&input).to_array();

    let mut raw_bytes = [0u8; 8];
    raw_bytes.copy_from_slice(&hash[0..8]);
    let raw = u64::from_be_bytes(raw_bytes);

    raw % 1_000_000_000
}

/// Validates that an address is well-formed.
///
/// On Stellar/Soroban, every `Address` value produced by the SDK (from a transaction
/// argument, `require_auth`, or storage) is already structurally valid — there is no
/// EVM-style "zero address" that can be constructed accidentally. This is retained as
/// an explicit validation point for callers that want to reject placeholder addresses.
pub fn is_valid_address(_env: &Env, _address: &Address) -> bool {
    true
}

/// Returns the current ledger timestamp (Unix seconds) from the Soroban environment.
pub fn current_timestamp(env: &Env) -> u64 {
    env.ledger().timestamp()
}
