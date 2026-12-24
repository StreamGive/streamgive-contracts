// SPDX-License-Identifier: Apache-2.0
use soroban_sdk::{contractevent, Address, Bytes, BytesN};

use crate::Config;

/// Event emitted when a new admin is proposed.
#[contractevent(topics = ["propadmin"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct ProposedAdminEvent {
    pub admin: Address,
}

/// Event emitted when a proposed admin accepts the role.
#[contractevent(topics = ["acptadmin"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct AcceptedAdminEvent {
    pub admin: Address,
}

/// Event emitted when a pending admin proposal is cancelled.
#[contractevent(topics = ["canceladm"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct CancelledAdminEvent {
    pub data: (),
}

/// Event emitted when the admin permanently renounces control.
#[contractevent(topics = ["renounce"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct RenouncedAdminEvent {
    pub data: (),
}

/// Event emitted when the vault is paused.
#[contractevent(topics = ["pause"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct PausedEvent {
    pub data: (),
}

/// Event emitted when the vault is unpaused.
#[contractevent(topics = ["unpause"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct UnpausedEvent {
    pub data: (),
}

/// Event emitted when a new stream is created.
#[contractevent(topics = ["created"], data_format = "vec")]
#[allow(missing_docs)]
pub struct CreatedEvent {
    #[topic]
    pub stream_id: u64,
    pub donor: Address,
    pub ngo: Address,
    pub token: Address,
    pub deposit: i128,
    pub rate: i128,
    /// The donor's optional tag for this stream (issue #341), empty when none
    /// was supplied.
    pub memo: Bytes,
}

/// Event emitted on each withdrawal from a stream.
#[contractevent(topics = ["withdraw"], data_format = "vec")]
#[allow(missing_docs)]
pub struct WithdrawnEvent {
    #[topic]
    pub stream_id: u64,
    pub accrued: i128,
    pub fee: i128,
    pub net: i128,
    /// Where the net payout was actually sent: the NGO's configured payout
    /// address if one is set, otherwise the NGO owner address itself.
    pub payout: Address,
}

/// Emitted once when a stream's balance reaches zero and its status becomes
/// `Drained` (issue #344). Carries the stream id and the cumulative amount
/// paid to the NGO over the stream's life, so an indexer can mark the stream
/// finished without recomputing the transition from `withdraw` events.
#[contractevent(topics = ["drained"], data_format = "vec")]
#[allow(missing_docs)]
pub struct DrainedEvent {
    #[topic]
    pub stream_id: u64,
    /// The stream's `withdrawn` total at the moment it emptied.
    pub total_paid: i128,
}

/// Emitted by `set_memo` when a donor replaces a stream's tag (issue #441).
/// Carries both values so an indexer can update its copy without keeping the
/// old memo itself.
#[contractevent(topics = ["memoset"], data_format = "vec")]
pub struct MemoSetEvent {
    #[topic]
    pub stream_id: u64,
    pub old_memo: Bytes,
    pub new_memo: Bytes,
}

/// Event emitted when a stream is cancelled.
#[contractevent(topics = ["cancel"], data_format = "vec")]
#[allow(missing_docs)]
pub struct CancelledStreamEvent {
    #[topic]
    pub stream_id: u64,
    pub accrued: i128,
    pub refund: i128,
}

/// Event emitted when the NGO declines a stream.
#[contractevent(topics = ["decline"], data_format = "vec")]
#[allow(missing_docs)]
pub struct DeclinedStreamEvent {
    #[topic]
    pub stream_id: u64,
    pub accrued: i128,
    pub refund: i128,
}

/// Event emitted when a stream is topped up with additional funds.
#[contractevent(topics = ["topup"], data_format = "vec")]
#[allow(missing_docs)]
pub struct ToppedUpEvent {
    #[topic]
    pub stream_id: u64,
    pub amount: i128,
    pub settled: i128,
}

/// Emitted when a donor returns unspent balance without closing a stream.
#[contractevent(topics = ["reduce"], data_format = "vec")]
#[allow(missing_docs)]
pub struct BalanceReducedEvent {
    #[topic]
    pub stream_id: u64,
    pub amount: i128,
    pub remaining_balance: i128,
}

/// Event emitted when a stream's per-second rate is modified.
#[contractevent(topics = ["ratemod"], data_format = "vec")]
#[allow(missing_docs)]
pub struct RateModifiedEvent {
    #[topic]
    pub stream_id: u64,
    pub old_rate: i128,
    pub new_rate: i128,
    pub settled: i128,
}

/// Event emitted when a stream is transferred to a new NGO.
#[contractevent(topics = ["transfer"], data_format = "vec")]
#[allow(missing_docs)]
pub struct TransferStreamEvent {
    #[topic]
    pub stream_id: u64,
    pub old_ngo: Address,
    pub new_ngo: Address,
    pub settled: i128,
}

/// Event emitted when a stream is paused by the donor.
#[contractevent(topics = ["strmpause"], data_format = "vec")]
#[allow(missing_docs)]
pub struct PausedStreamEvent {
    #[topic]
    pub stream_id: u64,
    pub settled: i128,
}

/// Event emitted when a paused stream is resumed by the donor.
#[contractevent(topics = ["strmresume"], data_format = "vec")]
#[allow(missing_docs)]
pub struct ResumedStreamEvent {
    #[topic]
    pub stream_id: u64,
}

/// Event emitted when the treasury address is set.
#[contractevent(topics = ["treasset"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct TreasurySetEvent {
    pub treasury: Address,
}

/// Event emitted when the global fee basis points are configured.
#[contractevent(topics = ["feeset"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct FeeBpsSetEvent {
    pub fee_bps: u32,
}

/// Event emitted when a per-token fee override is set.
#[contractevent(topics = ["tokfeeset"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct TokenFeeBpsSetEvent {
    #[topic]
    pub token: Address,
    pub fee_bps: u32,
}

/// Event emitted when a per-token fee override is cleared.
#[contractevent(topics = ["tokfeeclr"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct TokenFeeBpsClearedEvent {
    #[topic]
    pub token: Address,
    pub data: (),
}

/// Event emitted when the per-donor stream cap is configured.
#[contractevent(topics = ["maxstrm"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct MaxStreamsPerDonorSetEvent {
    pub limit: u64,
}

/// Event emitted when the maximum per-second rate is set.
#[contractevent(topics = ["maxrate"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct MaxRateSetEvent {
    pub max_rate: i128,
}

/// Event emitted when the maximum per-second rate ceiling is cleared.
#[contractevent(topics = ["maxrtclr"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct MaxRateClearedEvent {
    pub data: (),
}

/// Event emitted when the maximum deposit per stream is configured.
#[contractevent(topics = ["maxdep"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct MaxDepositPerStreamSetEvent {
    pub max_deposit: i128,
}

/// Event emitted when the maximum deposit per stream is cleared.
#[contractevent(topics = ["maxdepclr"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct MaxDepositPerStreamClearedEvent {
    pub data: (),
}

/// Event emitted when a per-token total deposit cap is configured.
#[contractevent(topics = ["tokcapset"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct TokenCapSetEvent {
    #[topic]
    pub token: Address,
    pub cap: i128,
}

/// Event emitted when a per-token total deposit cap is cleared.
#[contractevent(topics = ["tokcapclr"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct TokenCapClearedEvent {
    #[topic]
    pub token: Address,
    pub data: (),
}

/// Event emitted when the minimum stream duration is configured.
#[contractevent(topics = ["mindur"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct MinDurationSetEvent {
    pub min_duration: u64,
}

/// Event emitted when a stream is rescued by the admin during a pause.
#[contractevent(topics = ["rescue"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct RescuedStreamEvent {
    #[topic]
    pub stream_id: u64,
    pub refund: i128,
}

/// Event emitted when the treasury address is cleared.
#[contractevent(topics = ["treclr"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct TreasuryClearedEvent {
    pub data: (),
}

/// Event emitted when the minimum deposit is configured.
#[contractevent(topics = ["mindep"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct MinDepositSetEvent {
    pub min_deposit: i128,
}

/// Event emitted when the cancelled-stream retention window is configured.
#[contractevent(topics = ["grceset"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct CancelGraceLedgersSetEvent {
    pub grace_ledgers: u32,
}

/// Event emitted when the NGO registry address is set.
#[contractevent(topics = ["regset"], data_format = "vec")]
#[allow(missing_docs)]
pub struct RegistrySetEvent {
    pub registry: Address,
    pub previous_registry: Option<Address>,
}

/// Event emitted when the NGO registry address is cleared.
#[contractevent(topics = ["regclr"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct RegistryClearedEvent {
    pub data: (),
}

/// Event emitted when an NGO configures a payout address.
#[contractevent(topics = ["payoutset"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct PayoutAddressSetEvent {
    #[topic]
    pub ngo: Address,
    pub payout: Address,
}

/// Event emitted when the contract is initialized.
#[contractevent(topics = ["init"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct InitializedEvent {
    pub admin: Address,
}

/// Event emitted when the contract is upgraded.
#[contractevent(topics = ["upgrade"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct UpgradedEvent {
    pub new_wasm_hash: BytesN<32>,
}

/// Emitted by `execute_upgrade` with the full configuration in force as the
/// upgraded code takes over (issue #443). New code may introduce settings that
/// take their defaults silently; this gives indexers an explicit baseline
/// for the new contract version instead of leaving them to infer it.
#[contractevent(topics = ["config_snapshot"], data_format = "single-value")]
pub struct ConfigSnapshotEvent {
    pub config: Config,
}

/// Event emitted when a timelocked upgrade is proposed.
#[contractevent(topics = ["uppropose"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct UpgradeProposedEvent {
    #[topic]
    pub new_wasm_hash: BytesN<32>,
    pub executable_at: u64,
}

/// Event emitted when a pending upgrade is cancelled.
#[contractevent(topics = ["upcancel"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct UpgradeCancelledEvent {
    pub new_wasm_hash: BytesN<32>,
}

/// Event emitted when the upgrade timelock delay is configured.
#[contractevent(topics = ["updelay"], data_format = "single-value")]
#[allow(missing_docs)]
pub struct UpgradeDelaySetEvent {
    pub delay: u64,
}

/// Emitted by `sweep_surplus` / `sweep_surplus_to` when the admin moves
/// tokens that were sent to the vault by mistake (above the committed balance
/// for that token) to an explicit destination. See issues #346 and #439.
#[contractevent(topics = ["sweep"], data_format = "vec")]
#[allow(missing_docs)]
pub struct SurplusSweptEvent {
    #[topic]
    pub token: Address,
    pub amount: i128,
    pub destination: Address,
}
