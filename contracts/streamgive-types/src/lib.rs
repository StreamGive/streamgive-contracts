// SPDX-License-Identifier: Apache-2.0
//! Shared data types used across the StreamGive contracts.
#![no_std]
#![allow(missing_docs)]
use soroban_sdk::{contracttype, Address, String};

/// A registered NGO record, shared between the ngo-registry and donation-vault
/// contracts. Keeping it in one place prevents the two contracts from drifting
/// apart and causing silent decode failures during cross-contract calls.
#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct Ngo {
    /// The address that registered and owns this NGO record.
    pub owner: Address,
    /// Human-readable display name of the NGO.
    pub name: String,
    /// Whether the NGO is currently marked as verified.
    pub verified: bool,
    /// Optional owner-supplied reference to off-chain metadata (a website,
    /// description, or logo). `None` until the owner calls `set_metadata_uri`.
    pub metadata_uri: Option<String>,
    /// Optional ledger timestamp at which this verification lapses. `None`
    /// means the verification never expires.
    pub verified_until: Option<u64>,
    /// Bitmask of category tags chosen by the owner, expressed as the bitwise
    /// OR of `CATEGORY_*` constants. `0` means uncategorised. Set via
    /// `set_categories`; locked once the NGO is verified (the owner must
    /// request revocation to change it after approval). Readable via
    /// `categories()` or `get_ngo()`.
    pub categories: u32,
    /// Optional pending new owner address. Set by `propose_owner_transfer` and
    /// cleared by `accept_owner_transfer` or `cancel_owner_transfer`. `None`
    /// means no ownership transfer is pending.
    pub pending_owner: Option<Address>,
    /// Optional ISO 3166-1 alpha-2 country code set by the owner, indicating
    /// the primary country where the NGO operates. Must be exactly two ASCII
    /// uppercase letters (e.g. `"NG"` for Nigeria). `None` until the owner
    /// calls `set_country_code`. See issue #445.
    pub country_code: Option<String>,
}
