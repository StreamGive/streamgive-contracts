// SPDX-License-Identifier: Apache-2.0
//! Public entry point regressions for batch operations and fee configuration.

use donation_vault::{DonationVault, DonationVaultArgs, DonationVaultClient, Error, StreamStatus};
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::token::{Client as TokenClient, StellarAssetClient};
use soroban_sdk::{Address, Env};

struct Setup<'a> {
    env: Env,
    client: DonationVaultClient<'a>,
    token: TokenClient<'a>,
    token_admin: StellarAssetClient<'a>,
    donor: Address,
    ngo: Address,
}

fn setup() -> Setup<'static> {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let vault = env.register(DonationVault, DonationVaultArgs::__constructor(&admin));
    let asset = env.register_stellar_asset_contract_v2(admin);
    Setup {
        client: DonationVaultClient::new(&env, &vault),
        token: TokenClient::new(&env, &asset.address()),
        token_admin: StellarAssetClient::new(&env, &asset.address()),
        donor: Address::generate(&env),
        ngo: Address::generate(&env),
        env,
    }
}

#[test]
fn positive_fee_requires_treasury() {
    let s = setup();
    assert_eq!(s.client.treasury(), None);
    assert_eq!(
        s.client.try_set_fee_bps(&100),
        Err(Ok(Error::FeeRequiresTreasury))
    );
    assert_eq!(s.client.fee_bps(), 0);

    s.client.set_treasury(&Address::generate(&s.env));
    s.client.set_fee_bps(&100);
    assert_eq!(s.client.fee_bps(), 100);
}

#[test]
fn batches_reject_nonadjacent_duplicate_stream_ids() {
    let s = setup();
    s.token_admin.mint(&s.donor, &2_000);
    let first = s
        .client
        .create_stream(&s.donor, &s.ngo, &s.token.address, &1_000, &10);
    let second = s
        .client
        .create_stream(&s.donor, &s.ngo, &s.token.address, &1_000, &5);
    s.env.ledger().with_mut(|l| l.timestamp += 20);
    let ids = soroban_sdk::vec![&s.env, first, second, first];
    assert_eq!(
        s.client.try_cancel_streams(&ids),
        Err(Ok(Error::DuplicateStreamId))
    );
    assert_eq!(
        s.client.try_withdraw_batch(&ids),
        Err(Ok(Error::DuplicateStreamId))
    );
    assert_eq!(s.token.balance(&s.client.address), 2_000);
}

#[test]
fn cancel_streams_rejects_foreign_stream_atomically() {
    let s = setup();
    let other = Address::generate(&s.env);
    s.token_admin.mint(&s.donor, &1_000);
    s.token_admin.mint(&other, &600);
    let own = s
        .client
        .create_stream(&s.donor, &s.ngo, &s.token.address, &1_000, &10);
    let foreign = s
        .client
        .create_stream(&other, &s.ngo, &s.token.address, &600, &5);
    s.env.ledger().with_mut(|l| l.timestamp += 20);
    let before_own = s.client.get_stream(&own);
    let before_foreign = s.client.get_stream(&foreign);

    let ids = soroban_sdk::vec![&s.env, own, foreign];
    assert_eq!(
        s.client.try_cancel_streams(&ids),
        Err(Ok(Error::NotStreamOwner))
    );
    assert_eq!(s.client.get_stream(&own), before_own);
    assert_eq!(s.client.get_stream(&foreign), before_foreign);
    assert_eq!(s.token.balance(&s.donor), 0);
    assert_eq!(s.token.balance(&other), 0);
    assert_eq!(s.token.balance(&s.ngo), 0);
    assert_eq!(s.token.balance(&s.client.address), 1_600);
}

#[test]
fn cancel_streams_refunds_in_request_order_and_settles_each_stream() {
    let s = setup();
    s.token_admin.mint(&s.donor, &2_000);
    let first = s
        .client
        .create_stream(&s.donor, &s.ngo, &s.token.address, &1_000, &10);
    let second = s
        .client
        .create_stream(&s.donor, &s.ngo, &s.token.address, &600, &5);
    let third = s
        .client
        .create_stream(&s.donor, &s.ngo, &s.token.address, &400, &2);
    s.env.ledger().with_mut(|l| l.timestamp += 20);

    let ids = soroban_sdk::vec![&s.env, third, first, second];
    assert_eq!(
        s.client.cancel_streams(&ids),
        soroban_sdk::vec![&s.env, 360i128, 800, 500]
    );
    for id in ids.iter() {
        let stream = s.client.get_stream(&id);
        assert_eq!(stream.status, StreamStatus::Cancelled);
        assert_eq!(stream.balance, 0);
        assert_eq!(stream.rate, 0);
    }
    assert_eq!(s.token.balance(&s.donor), 1_660);
    assert_eq!(s.token.balance(&s.ngo), 340);
    assert_eq!(s.token.balance(&s.client.address), 0);
}
