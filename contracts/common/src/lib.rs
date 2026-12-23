// SPDX-License-Identifier: Apache-2.0
//! Shared constants used by the StreamGive contracts.
#![no_std]

pub mod test_helpers;

/// Approximate ledgers per day at a 5-second close time. Used to express
/// storage TTLs (which the network counts in ledgers, not wall time) in
/// human terms.
pub const DAY_IN_LEDGERS: u32 = 17_280;

/// Instance storage bump amount (30 days in ledgers).
pub const INSTANCE_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;

/// Instance storage lifetime threshold (29 days in ledgers).
pub const INSTANCE_LIFETIME_THRESHOLD: u32 = INSTANCE_BUMP_AMOUNT - DAY_IN_LEDGERS;

/// Persistent entry bump amount (90 days in ledgers).
pub const PERSISTENT_BUMP_AMOUNT: u32 = 90 * DAY_IN_LEDGERS;

/// Persistent entry lifetime threshold (89 days in ledgers).
pub const PERSISTENT_LIFETIME_THRESHOLD: u32 = PERSISTENT_BUMP_AMOUNT - DAY_IN_LEDGERS;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_in_ledgers_is_17280() {
        assert_eq!(DAY_IN_LEDGERS, 17_280);
    }

    #[test]
    fn lifetime_thresholds_are_below_their_bump_amounts() {
        let instance_threshold = INSTANCE_LIFETIME_THRESHOLD;
        let instance_bump = INSTANCE_BUMP_AMOUNT;
        let persistent_threshold = PERSISTENT_LIFETIME_THRESHOLD;
        let persistent_bump = PERSISTENT_BUMP_AMOUNT;

        assert!(instance_threshold < instance_bump);
        assert!(persistent_threshold < persistent_bump);
    }
}
