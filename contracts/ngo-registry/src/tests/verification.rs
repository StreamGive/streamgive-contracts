// SPDX-License-Identifier: Apache-2.0
//! Tests for reviewing NGOs: `approve_ngo`, `batch_approve`, `revoke_ngo`,
//! `reject_ngo`, approver permissions, verification expiry and renewal,
//! `verified_count` and `verification_status`.

use super::helpers::*;
use crate::*;
use common::test_helpers::{SAMPLE_TIMESTAMP, VERIFY_PERIOD_SECONDS};
use soroban_sdk::testutils::{Address as _, Events as _, Ledger};
use soroban_sdk::{symbol_short, vec, IntoVal, Vec};

// ── is_verified ───────────────────────────────────────────────────────────────

#[test]
fn is_verified_returns_false_for_registered_unverified_ngo() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    assert!(!client.is_verified(&owner));
}

#[test]
fn is_verified_returns_true_for_verified_ngo() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    assert!(client.is_verified(&owner));
}

#[test]
fn is_verified_returns_false_for_unknown_address() {
    let (env, client, _admin) = setup();
    let random = Address::generate(&env);

    assert!(!client.is_verified(&random));
}

#[test]
fn is_verified_returns_false_for_revoked_ngo() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);
    assert!(client.is_verified(&owner));

    client.revoke_ngo(&admin, &owner);
    assert!(!client.is_verified(&owner));
}

// ── approve_ngo and batch_approve ─────────────────────────────────────────────

#[test]
fn approve_ngo_marks_verified() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    let name = String::from_str(&env, "Red Cross");
    client.register(&owner, &name);

    client.approve_ngo(&admin, &owner);

    let ngo = client.get_ngo(&owner);
    assert!(ngo.verified);
}

#[test]
fn approve_ngo_twice_fails() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    let name = String::from_str(&env, "Red Cross");
    client.register(&owner, &name);

    client.approve_ngo(&admin, &owner);

    let result = client.try_approve_ngo(&admin, &owner);
    assert_eq!(result, Err(Ok(Error::AlreadyVerified)));
    assert!(client.get_ngo(&owner).verified);
}

#[test]
fn approve_unregistered_ngo_fails() {
    let (env, client, admin) = setup();
    let random = Address::generate(&env);

    let result = client.try_approve_ngo(&admin, &random);
    assert_eq!(result, Err(Ok(Error::NotRegistered)));
}

#[test]
fn batch_approve_approves_each_ngo_and_publishes_events() {
    let (env, client, admin) = setup();
    let a = Address::generate(&env);
    let b = Address::generate(&env);
    let c = Address::generate(&env);
    client.register(&a, &String::from_str(&env, "Red Cross"));
    client.register(&b, &String::from_str(&env, "Oxfam"));
    client.register(&c, &String::from_str(&env, "Save the Children"));

    client.batch_approve(&admin, &vec![&env, a.clone(), b.clone(), c.clone()]);

    // One `approved` event per NGO, in batch order. Checked before any other
    // call, because `events().all()` only covers the most recent invocation.
    assert_eq!(
        env.events().all(),
        vec![
            &env,
            (
                client.address.clone(),
                (symbol_short!("approved"), a.clone()).into_val(&env),
                ().into_val(&env),
            ),
            (
                client.address.clone(),
                (symbol_short!("approved"), b.clone()).into_val(&env),
                ().into_val(&env),
            ),
            (
                client.address.clone(),
                (symbol_short!("approved"), c.clone()).into_val(&env),
                ().into_val(&env),
            ),
        ]
    );

    assert!(client.get_ngo(&a).verified);
    assert!(client.get_ngo(&b).verified);
    assert!(client.get_ngo(&c).verified);
}

#[test]
fn batch_approve_reverts_atomically_on_unregistered_ngo() {
    let (env, client, admin) = setup();
    let registered = Address::generate(&env);
    let unknown = Address::generate(&env);
    client.register(&registered, &String::from_str(&env, "Red Cross"));

    let result = client.try_batch_approve(&admin, &vec![&env, registered.clone(), unknown]);

    assert_eq!(result, Err(Ok(Error::NotRegistered)));
    // The whole batch rolls back: the registered NGO is still pending.
    assert!(!client.get_ngo(&registered).verified);
}

#[test]
fn batch_approve_reverts_atomically_on_already_verified_ngo() {
    let (env, client, admin) = setup();
    let verified = Address::generate(&env);
    let pending = Address::generate(&env);
    client.register(&verified, &String::from_str(&env, "Red Cross"));
    client.register(&pending, &String::from_str(&env, "Oxfam"));
    client.approve_ngo(&admin, &verified);

    let result = client.try_batch_approve(&admin, &vec![&env, pending.clone(), verified.clone()]);

    assert_eq!(result, Err(Ok(Error::AlreadyVerified)));
    assert!(!client.get_ngo(&pending).verified);
    assert!(client.get_ngo(&verified).verified);
}

#[test]
fn batch_approve_rejects_a_duplicate_owner() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    let result = client.try_batch_approve(&admin, &vec![&env, owner.clone(), owner.clone()]);

    assert_eq!(result, Err(Ok(Error::AlreadyVerified)));
    assert!(!client.get_ngo(&owner).verified);
}

#[test]
fn batch_approve_empty_batch_is_a_noop() {
    let (env, client, admin) = setup();
    let empty: Vec<Address> = Vec::new(&env);

    assert_eq!(client.try_batch_approve(&admin, &empty), Ok(Ok(())));
    assert_eq!(env.events().all().events().len(), 0);
}

#[test]
fn batch_approve_bumps_instance_and_ngo_ttl() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    age_past_thresholds(&env, &client, &owner);

    client.batch_approve(&admin, &vec![&env, owner.clone()]);

    assert_ttls_bumped(&env, &client, &owner);
}

#[test]
#[should_panic]
fn batch_approve_without_admin_auth_fails() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    env.mock_auths(&[]);
    client.batch_approve(&admin, &vec![&env, owner]);
}

#[test]
fn approve_ngo_bumps_instance_and_ngo_ttl() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    age_past_thresholds(&env, &client, &owner);

    client.approve_ngo(&admin, &owner);

    assert_ttls_bumped(&env, &client, &owner);
}

#[test]
fn approve_ngo_publishes_event() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    client.approve_ngo(&admin, &owner);

    // Events are cleared per top-level call; only the approved event is visible.
    assert_eq!(
        env.events().all(),
        soroban_sdk::vec![
            &env,
            (
                client.address.clone(),
                (symbol_short!("approved"), owner).into_val(&env),
                ().into_val(&env),
            ),
        ]
    );
}

// ── revoke_ngo ────────────────────────────────────────────────────────────────

#[test]
fn revoke_ngo_clears_verified_status() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    let name = String::from_str(&env, "Red Cross");
    client.register(&owner, &name);

    client.approve_ngo(&admin, &owner);
    assert!(client.get_ngo(&owner).verified);

    client.revoke_ngo(&admin, &owner);

    let ngo = client.get_ngo(&owner);
    assert!(!ngo.verified);
}

#[test]
fn revoke_unverified_ngo_fails() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    let name = String::from_str(&env, "Red Cross");
    client.register(&owner, &name);

    let result = client.try_revoke_ngo(&admin, &owner);
    assert_eq!(result, Err(Ok(Error::NotVerified)));
    assert!(!client.get_ngo(&owner).verified);
}

#[test]
fn revoke_unregistered_ngo_fails() {
    let (env, client, admin) = setup();
    let random = Address::generate(&env);

    let result = client.try_revoke_ngo(&admin, &random);
    assert_eq!(result, Err(Ok(Error::NotRegistered)));
}

#[test]
fn full_lifecycle_approve_revoke_reapprove() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    let name = String::from_str(&env, "Red Cross");

    // 1. Register NGO
    client.register(&owner, &name);
    assert_eq!(
        env.events().all(),
        vec![
            &env,
            (
                client.address.clone(),
                (symbol_short!("register"), owner.clone()).into_val(&env),
                name.clone().into_val(&env),
            ),
        ]
    );
    let ngo = client.get_ngo(&owner);
    assert_eq!(ngo.owner, owner);
    assert_eq!(ngo.name, name);
    assert!(!ngo.verified);

    // 2. Approve NGO
    client.approve_ngo(&admin, &owner);
    assert_eq!(
        env.events().all(),
        vec![
            &env,
            (
                client.address.clone(),
                (symbol_short!("approved"), owner.clone()).into_val(&env),
                ().into_val(&env),
            ),
        ]
    );
    let ngo = client.get_ngo(&owner);
    assert_eq!(ngo.owner, owner);
    assert_eq!(ngo.name, name);
    assert!(ngo.verified);

    // 3. Revoke NGO
    client.revoke_ngo(&admin, &owner);
    assert_eq!(
        env.events().all(),
        vec![
            &env,
            (
                client.address.clone(),
                (symbol_short!("revoked"), owner.clone()).into_val(&env),
                ().into_val(&env),
            ),
        ]
    );
    let ngo = client.get_ngo(&owner);
    assert_eq!(ngo.owner, owner);
    assert_eq!(ngo.name, name);
    assert!(!ngo.verified);

    // 4. Reapprove NGO
    client.approve_ngo(&admin, &owner);
    assert_eq!(
        env.events().all(),
        vec![
            &env,
            (
                client.address.clone(),
                (symbol_short!("approved"), owner.clone()).into_val(&env),
                ().into_val(&env),
            ),
        ]
    );
    let ngo = client.get_ngo(&owner);
    assert_eq!(ngo.owner, owner);
    assert_eq!(ngo.name, name);
    assert!(ngo.verified);
}

#[test]
fn revoke_ngo_bumps_instance_and_ngo_ttl() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);
    age_past_thresholds(&env, &client, &owner);

    client.revoke_ngo(&admin, &owner);

    assert_ttls_bumped(&env, &client, &owner);
}

#[test]
fn revoke_ngo_publishes_event() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    client.revoke_ngo(&admin, &owner);

    // Events are cleared per top-level call; only the revoked event is visible.
    assert_eq!(
        env.events().all(),
        soroban_sdk::vec![
            &env,
            (
                client.address.clone(),
                (symbol_short!("revoked"), owner).into_val(&env),
                ().into_val(&env),
            ),
        ]
    );
}

// ── Approver permissions ──────────────────────────────────────────────────────

#[test]
fn admin_can_review_without_being_listed() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    // The admin is not part of the explicit approver list...
    assert!(!client.is_approver(&admin));
    // ...but still approves and revokes as before.
    client.approve_ngo(&admin, &owner);
    assert!(client.get_ngo(&owner).verified);
    client.revoke_ngo(&admin, &owner);
    assert!(!client.get_ngo(&owner).verified);
}

#[test]
fn approver_can_approve_and_revoke() {
    let (env, client, _admin) = setup();
    let reviewer = Address::generate(&env);
    let owner = Address::generate(&env);
    client.add_approver(&reviewer);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    client.approve_ngo(&reviewer, &owner);
    // The approver, not the admin, is the sole authorizer. Check before any
    // other contract call replaces the recorded auths.
    assert_sole_auth(&env, &client, &reviewer, "approve_ngo");
    assert!(client.get_ngo(&owner).verified);

    client.revoke_ngo(&reviewer, &owner);
    assert_sole_auth(&env, &client, &reviewer, "revoke_ngo");
    assert!(!client.get_ngo(&owner).verified);
}

#[test]
fn approver_can_batch_approve() {
    let (env, client, _admin) = setup();
    let reviewer = Address::generate(&env);
    let a = Address::generate(&env);
    let b = Address::generate(&env);
    client.add_approver(&reviewer);
    client.register(&a, &String::from_str(&env, "Red Cross"));
    client.register(&b, &String::from_str(&env, "Oxfam"));

    client.batch_approve(&reviewer, &vec![&env, a.clone(), b.clone()]);

    assert!(client.get_ngo(&a).verified);
    assert!(client.get_ngo(&b).verified);
}

#[test]
fn non_approver_cannot_approve() {
    let (env, client, _admin) = setup();
    let stranger = Address::generate(&env);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    assert_eq!(
        client.try_approve_ngo(&stranger, &owner),
        Err(Ok(Error::NotApprover))
    );
    assert!(!client.get_ngo(&owner).verified);
}

#[test]
fn non_approver_cannot_batch_approve() {
    let (env, client, _admin) = setup();
    let stranger = Address::generate(&env);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    assert_eq!(
        client.try_batch_approve(&stranger, &vec![&env, owner.clone()]),
        Err(Ok(Error::NotApprover))
    );
    assert!(!client.get_ngo(&owner).verified);
}

#[test]
fn non_approver_cannot_revoke() {
    let (env, client, admin) = setup();
    let stranger = Address::generate(&env);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    assert_eq!(
        client.try_revoke_ngo(&stranger, &owner),
        Err(Ok(Error::NotApprover))
    );
    assert!(client.get_ngo(&owner).verified);
}

#[test]
fn removed_approver_can_no_longer_review() {
    let (env, client, _admin) = setup();
    let reviewer = Address::generate(&env);
    let owner = Address::generate(&env);
    client.add_approver(&reviewer);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.remove_approver(&reviewer);

    assert_eq!(
        client.try_approve_ngo(&reviewer, &owner),
        Err(Ok(Error::NotApprover))
    );
}

#[test]
fn admin_can_reject_without_being_listed() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    assert!(!client.is_approver(&admin));
    client.reject_ngo(&admin, &owner, &3);

    assert_eq!(client.try_get_ngo(&owner), Err(Ok(Error::NotRegistered)));
}

#[test]
fn approver_can_reject() {
    let (env, client, _admin) = setup();
    let reviewer = Address::generate(&env);
    let owner = Address::generate(&env);
    client.add_approver(&reviewer);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    client.reject_ngo(&reviewer, &owner, &3);

    assert_sole_auth(&env, &client, &reviewer, "reject_ngo");
    assert_eq!(client.try_get_ngo(&owner), Err(Ok(Error::NotRegistered)));
}

#[test]
fn non_approver_cannot_reject() {
    let (env, client, _admin) = setup();
    let outsider = Address::generate(&env);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    let result = client.try_reject_ngo(&outsider, &owner, &3);

    assert_eq!(result, Err(Ok(Error::NotApprover)));
    assert!(!client.get_ngo(&owner).verified);
}

#[test]
fn removed_approver_can_no_longer_reject() {
    let (env, client, _admin) = setup();
    let reviewer = Address::generate(&env);
    let owner = Address::generate(&env);
    client.add_approver(&reviewer);
    client.remove_approver(&reviewer);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    let result = client.try_reject_ngo(&reviewer, &owner, &3);

    assert_eq!(result, Err(Ok(Error::NotApprover)));
}

// ── reject_ngo ────────────────────────────────────────────────────────────────

#[test]
fn reject_ngo_removes_pending_entry_and_emits_event() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    let reason_code = 7u32;
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    client.reject_ngo(&admin, &owner, &reason_code);

    // Events are cleared per top-level call, so only the rejected event shows.
    // Assert before the state reads below, which would reset the buffer.
    assert_eq!(
        env.events().all(),
        vec![
            &env,
            (
                client.address.clone(),
                (symbol_short!("rejected"), owner.clone()).into_val(&env),
                reason_code.into_val(&env),
            ),
        ]
    );

    assert_eq!(client.try_get_ngo(&owner), Err(Ok(Error::NotRegistered)));
    assert!(!client.is_verified(&owner));
    assert_eq!(client.total_ngos(), 0);
    assert_eq!(client.list_ngos(&0, &10).len(), 0);
}

#[test]
fn named_reject_reason_constants_have_the_documented_values() {
    assert_eq!(REJECT_REASON_INCOMPLETE, 0);
    assert_eq!(REJECT_REASON_DUPLICATE, 1);
    assert_eq!(REJECT_REASON_INELIGIBLE, 2);
    assert_eq!(REJECT_REASON_OTHER, 3);
}

#[test]
fn reject_ngo_accepts_a_named_reason_constant() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Named Reason NGO"));

    client.reject_ngo(&admin, &owner, &REJECT_REASON_INELIGIBLE);

    assert_eq!(client.try_get_ngo(&owner), Err(Ok(Error::NotRegistered)));
}

#[test]
fn reject_ngo_publishes_distinct_reason_codes() {
    let (env, client, admin) = setup();
    let a = Address::generate(&env);
    let b = Address::generate(&env);
    client.register(&a, &String::from_str(&env, "A"));
    client.register(&b, &String::from_str(&env, "B"));

    // Each call's events are asserted immediately, before the next call's
    // top-level invocation resets the buffer, so both reason codes are
    // actually checked rather than only the last one left standing.
    client.reject_ngo(&admin, &a, &1);
    assert_eq!(
        env.events().all(),
        vec![
            &env,
            (
                client.address.clone(),
                (symbol_short!("rejected"), a.clone()).into_val(&env),
                1u32.into_val(&env),
            ),
        ]
    );

    client.reject_ngo(&admin, &b, &99);
    assert_eq!(
        env.events().all(),
        vec![
            &env,
            (
                client.address.clone(),
                (symbol_short!("rejected"), b).into_val(&env),
                99u32.into_val(&env),
            ),
        ]
    );
}

#[test]
fn reject_ngo_rejects_a_verified_ngo() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    let result = client.try_reject_ngo(&admin, &owner, &3);

    assert_eq!(result, Err(Ok(Error::AlreadyVerified)));
    // Untouched: revoke_ngo is the way to undo an approval.
    assert!(client.get_ngo(&owner).verified);
    assert_eq!(client.total_ngos(), 1);
}

#[test]
fn reject_ngo_after_revocation_succeeds() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);
    client.revoke_ngo(&admin, &owner);

    client.reject_ngo(&admin, &owner, &3);

    assert_eq!(client.try_get_ngo(&owner), Err(Ok(Error::NotRegistered)));
    assert_eq!(client.total_ngos(), 0);
}

#[test]
fn reject_ngo_unknown_owner_fails() {
    let (env, client, admin) = setup();
    let unknown = Address::generate(&env);

    let result = client.try_reject_ngo(&admin, &unknown, &3);

    assert_eq!(result, Err(Ok(Error::NotRegistered)));
}

#[test]
#[should_panic]
fn reject_ngo_without_auth_fails() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    env.mock_auths(&[]);
    client.reject_ngo(&Address::generate(&env), &owner, &3);
}

#[test]
fn reject_ngo_frees_the_index_and_lets_the_owner_register_again() {
    let (env, client, admin) = setup();
    let a = Address::generate(&env);
    let b = Address::generate(&env);
    let c = Address::generate(&env);
    client.register(&a, &String::from_str(&env, "A"));
    client.register(&b, &String::from_str(&env, "B"));
    client.register(&c, &String::from_str(&env, "C"));

    client.reject_ngo(&admin, &b, &3);

    let owners = client.list_ngos(&0, &10);
    assert_eq!(owners.len(), 2);
    assert_eq!(owners.get(0).unwrap(), a);
    assert_eq!(owners.get(1).unwrap(), c);
    assert_eq!(client.total_ngos(), 2);

    // The rejected owner can apply again from scratch.
    client.register(&b, &String::from_str(&env, "B again"));
    assert!(!client.get_ngo(&b).verified);
    assert_eq!(client.total_ngos(), 3);
}

// ── verified_count ────────────────────────────────────────────────────────────

#[test]
fn verified_count_starts_at_zero() {
    let (_env, client, _admin) = setup();

    assert_eq!(client.verified_count(), 0);
}

#[test]
fn verified_count_increments_on_approve() {
    let (env, client, admin) = setup();
    let a = Address::generate(&env);
    let b = Address::generate(&env);
    client.register(&a, &String::from_str(&env, "A"));
    client.register(&b, &String::from_str(&env, "B"));

    client.approve_ngo(&admin, &a);
    assert_eq!(client.verified_count(), 1);
    client.approve_ngo(&admin, &b);
    assert_eq!(client.verified_count(), 2);
}

#[test]
fn verified_count_tracks_batch_approve() {
    let (env, client, admin) = setup();
    let a = Address::generate(&env);
    let b = Address::generate(&env);
    let c = Address::generate(&env);
    client.register(&a, &String::from_str(&env, "A"));
    client.register(&b, &String::from_str(&env, "B"));
    client.register(&c, &String::from_str(&env, "C"));

    client.batch_approve(&admin, &vec![&env, a, b, c]);

    assert_eq!(client.verified_count(), 3);
}

#[test]
fn verified_count_decrements_on_revoke() {
    let (env, client, admin) = setup();
    let a = Address::generate(&env);
    let b = Address::generate(&env);
    client.register(&a, &String::from_str(&env, "A"));
    client.register(&b, &String::from_str(&env, "B"));
    client.approve_ngo(&admin, &a);
    client.approve_ngo(&admin, &b);

    client.revoke_ngo(&admin, &a);
    assert_eq!(client.verified_count(), 1);
    client.revoke_ngo(&admin, &b);
    assert_eq!(client.verified_count(), 0);
}

#[test]
fn verified_count_unaffected_by_removing_an_unverified_ngo() {
    let (env, client, admin) = setup();
    let verified = Address::generate(&env);
    let pending = Address::generate(&env);
    client.register(&verified, &String::from_str(&env, "Verified"));
    client.register(&pending, &String::from_str(&env, "Pending"));
    client.approve_ngo(&admin, &verified);

    // Admin removal and owner-initiated unregister both drop unverified
    // entries only, so the verified tally is untouched.
    client.remove_ngo(&pending);
    assert_eq!(client.verified_count(), 1);

    let other = Address::generate(&env);
    client.register(&other, &String::from_str(&env, "Other"));
    client.unregister(&other);
    assert_eq!(client.verified_count(), 1);
}

#[test]
fn verified_count_decrements_when_a_verified_ngo_is_removed() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);
    assert_eq!(client.verified_count(), 1);

    // No public entry point removes a verified NGO — unregister, remove_ngo and
    // reject_ngo all refuse it — so drive the shared delete helper directly to
    // prove it keeps the counter honest.
    env.as_contract(&client.address, || {
        delete_ngo_entry(&env, &owner).unwrap();
    });

    assert_eq!(client.verified_count(), 0);
    assert_eq!(client.ngo_count(), 0);
}

#[test]
fn removing_a_verified_ngo_is_rejected_and_leaves_count_unchanged() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    assert_eq!(
        client.try_remove_ngo(&owner),
        Err(Ok(Error::AlreadyVerified))
    );
    assert_eq!(
        client.try_unregister(&owner),
        Err(Ok(Error::AlreadyVerified))
    );
    assert_eq!(
        client.try_reject_ngo(&admin, &owner, &1),
        Err(Ok(Error::AlreadyVerified))
    );
    assert_eq!(client.verified_count(), 1);
}

// ── Expiry and renewal ────────────────────────────────────────────────────────

#[test]
fn approve_without_period_never_expires() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    assert_eq!(client.get_ngo(&owner).verified_until, None);
    assert!(client.is_verified(&owner));

    // Without a period the verification is permanent, however far time moves.
    env.ledger().with_mut(|l| l.timestamp = 10_000_000);
    assert!(client.is_verified(&owner));
}

#[test]
fn approve_stamps_verified_until_from_period() {
    let (env, client, admin) = setup();
    env.ledger().with_mut(|l| l.timestamp = SAMPLE_TIMESTAMP);
    client.set_verify_period(&500);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    assert_eq!(client.get_ngo(&owner).verified_until, Some(1_500));
}

#[test]
fn is_verified_holds_until_the_boundary_then_lapses() {
    let (env, client, admin) = setup();
    client.set_verify_period(&VERIFY_PERIOD_SECONDS);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);
    assert_eq!(
        client.get_ngo(&owner).verified_until,
        Some(VERIFY_PERIOD_SECONDS)
    );

    // One second before the expiry the entry is still verified.
    env.ledger().with_mut(|l| l.timestamp = 999);
    assert!(client.is_verified(&owner));

    // At the expiry exactly, and after it, it is treated as unverified.
    env.ledger().with_mut(|l| l.timestamp = SAMPLE_TIMESTAMP);
    assert!(!client.is_verified(&owner));
    env.ledger().with_mut(|l| l.timestamp = 1_001);
    assert!(!client.is_verified(&owner));
}

#[test]
fn get_ngo_reports_unverified_after_expiry() {
    let (env, client, admin) = setup();
    client.set_verify_period(&VERIFY_PERIOD_SECONDS);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    env.ledger().with_mut(|l| l.timestamp = SAMPLE_TIMESTAMP);

    let ngo = client.get_ngo(&owner);
    assert!(!ngo.verified);
    // The stored expiry is kept so an admin can still renew the entry.
    assert_eq!(ngo.verified_until, Some(VERIFY_PERIOD_SECONDS));
}

#[test]
fn verified_until_is_none_without_a_period() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    assert_eq!(client.verified_until(&owner), None);
}

#[test]
fn verified_until_reports_a_future_expiry() {
    let (env, client, admin) = setup();
    env.ledger().with_mut(|l| l.timestamp = SAMPLE_TIMESTAMP);
    client.set_verify_period(&500);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    assert_eq!(client.verified_until(&owner), Some(1_500));
}

#[test]
fn verified_until_still_reports_a_past_expiry_after_it_lapses() {
    let (env, client, admin) = setup();
    client.set_verify_period(&VERIFY_PERIOD_SECONDS);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    env.ledger().with_mut(|l| l.timestamp = SAMPLE_TIMESTAMP);

    // Unlike is_verified/get_ngo's `verified` flag, this keeps reporting the
    // stored (now past) timestamp rather than collapsing to None.
    assert!(!client.is_verified(&owner));
    assert_eq!(client.verified_until(&owner), Some(VERIFY_PERIOD_SECONDS));
}

#[test]
fn verified_until_is_none_for_an_unknown_owner() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);

    assert_eq!(client.verified_until(&owner), None);
}

#[test]
fn renew_ngo_revives_a_lapsed_verification_and_emits_event() {
    let (env, client, admin) = setup();
    client.set_verify_period(&VERIFY_PERIOD_SECONDS);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    // Time moves well past the original expiry.
    env.ledger().with_mut(|l| l.timestamp = 4_000);
    assert!(!client.is_verified(&owner));

    client.renew_ngo(&owner);

    assert_eq!(
        env.events().all(),
        vec![
            &env,
            (
                client.address.clone(),
                (symbol_short!("renew"), owner.clone()).into_val(&env),
                5_000u64.into_val(&env),
            ),
        ]
    );
    assert!(client.is_verified(&owner));
    assert_eq!(client.get_ngo(&owner).verified_until, Some(5_000));
}

#[test]
fn renew_ngo_requires_admin_auth() {
    let (env, client, admin) = setup();
    client.set_verify_period(&VERIFY_PERIOD_SECONDS);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    client.renew_ngo(&owner);

    assert_sole_auth(&env, &client, &admin, "renew_ngo");
}

#[test]
fn renew_ngo_for_unregistered_ngo_fails() {
    let (env, client, _admin) = setup();
    client.set_verify_period(&VERIFY_PERIOD_SECONDS);
    let random = Address::generate(&env);

    assert_eq!(client.try_renew_ngo(&random), Err(Ok(Error::NotRegistered)));
}

#[test]
fn renew_ngo_for_unapproved_ngo_fails() {
    let (env, client, _admin) = setup();
    client.set_verify_period(&VERIFY_PERIOD_SECONDS);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));

    assert_eq!(client.try_renew_ngo(&owner), Err(Ok(Error::NotVerified)));
}

#[test]
fn renew_ngo_without_configured_period_fails() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);

    // No period is configured, so there is no expiry to extend.
    assert_eq!(client.try_renew_ngo(&owner), Err(Ok(Error::NoVerifyPeriod)));
}

#[test]
fn renew_ngo_after_revoke_fails() {
    let (env, client, admin) = setup();
    client.set_verify_period(&VERIFY_PERIOD_SECONDS);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);
    client.revoke_ngo(&admin, &owner);

    assert_eq!(client.try_renew_ngo(&owner), Err(Ok(Error::NotVerified)));
}

#[test]
fn revoke_clears_verified_until() {
    let (env, client, admin) = setup();
    client.set_verify_period(&VERIFY_PERIOD_SECONDS);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);
    assert_eq!(
        client.get_ngo(&owner).verified_until,
        Some(VERIFY_PERIOD_SECONDS)
    );

    client.revoke_ngo(&admin, &owner);

    assert_eq!(client.get_ngo(&owner).verified_until, None);
}

#[test]
fn renew_ngo_bumps_instance_and_ngo_ttl() {
    let (env, client, admin) = setup();
    client.set_verify_period(&VERIFY_PERIOD_SECONDS);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);
    age_past_thresholds(&env, &client, &owner);

    client.renew_ngo(&owner);

    assert_ttls_bumped(&env, &client, &owner);
}

// ── verification_status ───────────────────────────────────────────────────────

#[test]
fn verification_status_unknown_for_unregistered_address() {
    let (env, client, _admin) = setup();
    let stranger = Address::generate(&env);
    assert_eq!(
        client.verification_status(&stranger),
        VerificationStatus::Unknown
    );
}

#[test]
fn verification_status_pending_after_register() {
    let (env, client, _admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    assert_eq!(
        client.verification_status(&owner),
        VerificationStatus::Pending
    );
}

#[test]
fn verification_status_verified_after_approve() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);
    assert_eq!(
        client.verification_status(&owner),
        VerificationStatus::Verified
    );
}

#[test]
fn verification_status_revoked_after_revoke() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);
    client.revoke_ngo(&admin, &owner);
    assert_eq!(
        client.verification_status(&owner),
        VerificationStatus::Revoked
    );
}

#[test]
fn verification_status_expired_after_period_lapses() {
    let (env, client, admin) = setup();
    client.set_verify_period(&VERIFY_PERIOD_SECONDS);
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);
    assert_eq!(
        client.verification_status(&owner),
        VerificationStatus::Verified
    );

    env.ledger().with_mut(|l| l.timestamp = SAMPLE_TIMESTAMP);
    assert_eq!(
        client.verification_status(&owner),
        VerificationStatus::Expired
    );
}

#[test]
fn verification_status_verified_again_after_reapprove() {
    let (env, client, admin) = setup();
    let owner = Address::generate(&env);
    client.register(&owner, &String::from_str(&env, "Red Cross"));
    client.approve_ngo(&admin, &owner);
    client.revoke_ngo(&admin, &owner);
    assert_eq!(
        client.verification_status(&owner),
        VerificationStatus::Revoked
    );

    client.approve_ngo(&admin, &owner);
    assert_eq!(
        client.verification_status(&owner),
        VerificationStatus::Verified
    );
}
