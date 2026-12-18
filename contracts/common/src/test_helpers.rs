// SPDX-License-Identifier: Apache-2.0
//! Shared numeric constants for the contract test suites.
//!
//! Keeping these values here lets each test suite say what a repeated number
//! represents instead of scattering unexplained literals through assertions.

/// A representative 1,000-unit amount used for test deposits, balances, rates,
/// and limits.
pub const STANDARD_AMOUNT: i128 = 1_000;

/// A large representative amount or rate used to exercise upper bounds.
pub const LARGE_AMOUNT: i128 = 1_000_000;

/// The basis-point denominator used in protocol fee calculations.
pub const BPS_DENOMINATOR: i128 = 10_000;

/// Seconds in one hour, used for timelock tests.
pub const SECONDS_PER_HOUR: u64 = 3_600;

/// Seconds in one day, used by time-based and monthly-rate tests.
pub const SECONDS_PER_DAY: u64 = 86_400;

/// A representative ledger timestamp for time-dependent tests.
pub const SAMPLE_TIMESTAMP: u64 = 1_000;

/// A representative elapsed duration, in seconds, for time-dependent tests.
pub const SAMPLE_DURATION: u64 = 1_000;

/// A representative verification period, in seconds, for registry tests.
pub const VERIFY_PERIOD_SECONDS: u64 = 1_000;
