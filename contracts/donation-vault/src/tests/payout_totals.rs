// SPDX-License-Identifier: Apache-2.0
//! `total_withdrawn` and `total_fees_collected` must stay consistent with the
//! balances actually paid out across withdraw, withdraw_batch, withdraw_all
//! and cancel_stream.

use soroban_sdk::testutils::Ledger;
use soroban_sdk::Vec;

use crate::tests::helpers::*;
use crate::*;

#[test]
fn payout_totals_add_up_across_mixed_operations() {
    let s = setup();
    let donor_b = Address::generate(&s.env);
    let treasury = Address::generate(&s.env);
    s.client.set_treasury(&treasury);
    s.client.set_fee_bps(&500); // 5%

    s.token_admin.mint(&s.donor, &30_000);
    s.token_admin.mint(&donor_b, &10_000);

    let s1 = s.client.create_stream(&s.donor, &s.ngo, &s.token.address, &10_000, &10);
    let s2 = s.client.create_stream(&s.donor, &s.ngo, &s.token.address, &10_000, &20);
    let s3 = s.client.create_stream(&s.donor, &s.ngo, &s.token.address, &10_000, &40);
    let s4 = s.client.create_stream(&donor_b, &s.ngo, &s.token.address, &10_000, &10);

    // After every operation the totals must match what the NGO and treasury hold.
    let check = |gross_paid: i128| {
        let cfg = s.client.get_config();
        let ngo_bal = s.token.balance(&s.ngo);
        let treasury_bal = s.token.balance(&treasury);
        assert_eq!(cfg.total_withdrawn, gross_paid, "total_withdrawn == gross accrued paid");
        assert_eq!(cfg.total_fees_collected, gross_paid * 5 / 100, "fees are 5% of gross");
        assert_eq!(cfg.total_fees_collected, treasury_bal, "fees collected == treasury balance");
        assert_eq!(ngo_bal + treasury_bal, cfg.total_withdrawn, "net + fee == gross");
    };

    s.env.ledger().with_mut(|l| l.timestamp += 100);

    // 1. single withdraw: s1 accrued 1_000
    s.client.withdraw(&s1);
    check(1_000);

    // 2. batch withdraw: s2 accrued 2_000 + s3 accrued 4_000
    s.client.withdraw_batch(&Vec::from_array(&s.env, [s2, s3]));
    check(7_000);

    s.env.ledger().with_mut(|l| l.timestamp += 50);

    // 3. cancel: s4 never withdrawn, accrued 1_500 is paid out, remainder refunded
    s.client.cancel_stream(&s4);
    check(8_500);

    // 4. withdraw_all: s1 500 + s2 1_000 + s3 2_000 accrued since step 2
    s.client.withdraw_all(&s.ngo, &0, &10);
    check(12_000);
}