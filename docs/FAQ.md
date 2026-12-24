# Integrator FAQ

Short answers to questions that come up repeatedly when integrating the
contracts. Each answer links to the detailed reference.

## How do I turn a monthly amount into a stream rate?

Rates are in the token's smallest unit per second, not per month. Convert the
monthly amount to base units and divide by the number of seconds in the month,
rounding down so the stream never pays more than intended:

```text
rate = floor(monthly_amount_in_base_units / seconds_per_month)
```

For a 30-day month with a 7-decimal token, divide by `2,592,000`. Remember that
rounding down makes the stream last slightly longer than the nominal month.
See [Choosing a rate](./STREAM_LIFECYCLE.md#choosing-a-rate) for worked
examples, the smallest supported monthly amount, and common mistakes.

## Why does `withdraw` return less than the accrued amount?

`withdraw` returns the net amount transferred to the NGO. If the vault has a
treasury and an effective protocol fee, the fee is deducted from the gross
accrued amount before the payout; the configured payout address also receives
the funds rather than necessarily the NGO owner address. The `withdraw` event
reports `accrued`, `fee`, `net`, and `payout`, with `accrued = fee + net`. See
[Fees](./FEES.md), [the `withdraw` event](./EVENTS.md#withdraw), and
[the API reference](./API.md).

## Why does my stream show as drained?

A stream becomes `Drained` when its remaining `balance` reaches zero after
settling accrual, whether through a withdrawal or a settling call such as
`modify_rate`. The stream paid out in full; it was not cancelled. A drained
stream can still be topped up, which reactivates it, or cancelled, which moves
it to `Cancelled`. See [Drained](./GLOSSARY.md#drained),
[the `drained` event](./EVENTS.md#drained), and
[the lifecycle states](./STREAM_LIFECYCLE.md#lifecycle-states).

## Why is my cancellation refund smaller than the deposit?

Cancellation first settles everything that accrued up to the current ledger
time and pays it to the NGO (subject to any protocol fee). The refund is the
untouched remainder of the stream balance. If the stream has already accrued
nearly all of its deposit, the refund will be correspondingly small. See
[the stream lifecycle](./STREAM_LIFECYCLE.md) and
[the `cancel` event](./EVENTS.md#cancel).

## Why does my stream stop accruing or become unavailable?

Check the stream status and the vault state first:

- A stream paused with `pause_stream` accrues nothing until `resume_stream`.
- A vault paused with the admin `pause` blocks fund-moving calls. Donors can
  still cancel, and reads remain available; see [Pausing](../README.md#pausing).
- A stream with a future `start` accrues nothing before that timestamp.
- A stream or registry entry that is idle long enough can be archived by
  Stellar's TTL policy. `extend_stream` and `touch_ngo` are permissionless
  keep-alive calls; see
  [TTL expiry and keep-alive entry points](./STORAGE.md#ttl-expiry-and-keep-alive-entry-points).

## Why does `withdraw` return `NothingToWithdraw`?

The stream has accrued zero since its last checkpoint. This is normal for a
future-start stream before `start`, for a paused stream, or when no ledger time
has elapsed since the previous settlement. See
[the API reference](./API.md) and [the lifecycle](./STREAM_LIFECYCLE.md).

## Which tokens can I stream?

Use a standard fixed-balance Stellar asset, such as a Stellar Asset Contract.
The vault assumes transfers move the exact nominal amount and that the token
balance cannot change independently. Rebasing, yield-bearing, fee-on-transfer,
and clawback tokens are out of scope. See
[Supported tokens](./ARCHITECTURE.md#supported-tokens) and
[Limitations and non-goals](../README.md#limitations-and-non-goals).

## What is the difference between `cancel_stream` and `rescue_stream`?

`cancel_stream` is donor-authorized and settles accrued funds to the NGO before
refunding the remaining balance. `rescue_stream` is admin-authorized, works
only while the vault is paused, refunds the full remaining balance without
settling accrual, and is intended for incident response. Both mark the stream
permanently cancelled. See [Cancelling a stream](./DONORS.md#cancelling-a-stream)
and [the emergency rescue path](./STREAM_LIFECYCLE.md).

## What is the difference between `StreamCancelled` and `StreamAlreadyCancelled`?

`StreamCancelled` (code 15) means a mutation such as `top_up` or `modify_rate`
was attempted on a stream that was already closed out. `StreamAlreadyCancelled`
(code 49) means `cancel_stream`, `cancel_streams`, or `rescue_stream` was
called on a stream that had already been closed out. See the
[error code table](../README.md#error-codes).

## How should I decode errors and index events?

Inspect the numeric contract error code returned by the transaction and map it
through the append-only table in the [README](../README.md#error-codes). For
state reconstruction, consume the typed events in [EVENTS.md](./EVENTS.md) and
follow the ordering and replay guidance in [INDEXING.md](./INDEXING.md). The
[integration guide](./INTEGRATION.md) shows a complete read and submit flow.
