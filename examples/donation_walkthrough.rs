// SPDX-License-Identifier: Apache-2.0
//! End-to-end donation walkthrough for new contributors.
//!
//! This example drives both contracts through the full lifecycle: an NGO
//! registers and is approved in the registry, a donor opens a stream in the
//! vault, time passes, the NGO withdraws what accrued, and the donor cancels
//! the remainder. Run it with
//! `cargo run -p donation-vault --example donation_walkthrough`, or test it
//! with `cargo test -p donation-vault --example donation_walkthrough`.

use donation_vault::{DonationVault, DonationVaultArgs, DonationVaultClient, StreamStatus};
use ngo_registry::{NgoRegistry, NgoRegistryArgs, NgoRegistryClient};
use soroban_sdk::testutils::{Address as _, Ledger as _};
use soroban_sdk::{token, Address, Env, String};

fn run_walkthrough() {
    let env = Env::default();
    env.mock_all_auths();

    // The same admin runs the registry and the vault in this walkthrough.
    let admin = Address::generate(&env);

    // Deploy the NGO registry. The constructor stores the admin and opens
    // registration without a separate init call.
    let registry_id = env.register(NgoRegistry, NgoRegistryArgs::__constructor(&admin));
    let registry = NgoRegistryClient::new(&env, &registry_id);

    // Deploy the donation vault and point it at the registry so every new
    // stream checks that its NGO is verified before taking the deposit.
    let vault_id = env.register(DonationVault, DonationVaultArgs::__constructor(&admin));
    let vault = DonationVaultClient::new(&env, &vault_id);
    vault.set_registry(&registry_id);

    // Create a test token and fund the donor with 1,000 units.
    let token_admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(token_admin);
    let token = token::Client::new(&env, &sac.address());
    let token_admin_client = token::StellarAssetClient::new(&env, &sac.address());
    let donor = Address::generate(&env);
    let ngo = Address::generate(&env);
    token_admin_client.mint(&donor, &1_000);

    // Step 1: register the NGO in the registry. The NGO owner authorizes.
    let name = String::from_str(&env, "Example NGO");
    registry.register(&ngo, &name);
    assert!(!registry.get_ngo(&ngo).verified);

    // Step 2: an admin or authorized approver verifies the NGO. The vault
    // will reject create_stream until this succeeds.
    registry.approve_ngo(&admin, &ngo);
    assert!(registry.get_ngo(&ngo).verified);

    // Step 3: the donor opens a stream of 1,000 units at 10 units per second.
    // The whole deposit moves into the vault and starts accruing immediately.
    let stream_id = vault.create_stream(&donor, &ngo, &token.address, &1_000, &10);
    assert_eq!(token.balance(&vault_id), 1_000);

    // Step 4: advance ledger time by 40 seconds. At 10 units per second,
    // 400 units have accrued to the NGO and 600 remain in the stream.
    env.ledger().with_mut(|ledger| ledger.timestamp += 40);

    // Step 5: the NGO withdraws its accrued payout. The stream still has a
    // 600 unit balance, so it remains Active rather than Drained.
    let withdrawn = vault.withdraw(&stream_id);
    assert_eq!(withdrawn, 400);
    assert_eq!(token.balance(&ngo), 400);
    let active = vault.get_stream(&stream_id);
    assert_eq!(active.status, StreamStatus::Active);
    assert_eq!(active.balance, 600);

    // Step 6: the donor cancels the stream. Accrued funds settle first, the
    // remaining 600 units refund to the donor, and the stream closes for good.
    let refund = vault.cancel_stream(&stream_id);
    assert_eq!(refund, 600);
    assert_eq!(token.balance(&donor), 600);
    assert_eq!(token.balance(&vault_id), 0);
    let cancelled = vault.get_stream(&stream_id);
    assert_eq!(cancelled.status, StreamStatus::Cancelled);
    assert!(cancelled.is_cancelled());
    assert_eq!(cancelled.balance, 0);
    assert_eq!(cancelled.rate, 0);
}

fn main() {
    run_walkthrough();
    println!("donation walkthrough completed");
}

#[test]
fn donation_walkthrough() {
    run_walkthrough();
}
