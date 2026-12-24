# Stellar CLI cheat sheet

Common `stellar contract invoke` commands for the `donation-vault` and
`ngo-registry` on Stellar testnet. These examples submit transactions; the CLI
simulates them first, then sends them unless you pass `--send=no`.

## Set up your shell

Install the [Stellar CLI](https://developers.stellar.org/docs/tools/cli) and
create or import funded testnet identities. Replace the contract IDs with
those for your deployment (the deploy script records them in
[`deployments.json`](../deployments.json)).

```sh
export NETWORK=testnet
export ADMIN=admin-testnet
export DONOR=donor-testnet
export NGO=ngo-testnet
export TREASURY=treasury-testnet
export APPROVER=approver-testnet
export NEW_ADMIN=new-admin-testnet
export VAULT_ID="REPLACE_WITH_DONATION_VAULT_CONTRACT_ID"
export REGISTRY_ID="REPLACE_WITH_NGO_REGISTRY_CONTRACT_ID"
export TOKEN_ID="REPLACE_WITH_TOKEN_CONTRACT_ID"
export NEW_WASM_HASH="REPLACE_WITH_NEW_WASM_HASH"

export ADMIN_ADDRESS="$(stellar keys address "$ADMIN")"
export DONOR_ADDRESS="$(stellar keys address "$DONOR")"
export NGO_ADDRESS="$(stellar keys address "$NGO")"
export TREASURY_ADDRESS="$(stellar keys address "$TREASURY")"
export APPROVER_ADDRESS="$(stellar keys address "$APPROVER")"
export NEW_ADMIN_ADDRESS="$(stellar keys address "$NEW_ADMIN")"
```

`--source` names a local Stellar CLI identity that can sign the required
authorization. Address arguments such as `--admin`, `--donor`, and `--ngo`
should be explicit `G...` addresses. Contract arguments such as `--registry`
and `--token` use `C...` contract IDs. Replace the `REPLACE_WITH_...` values
above with the contract IDs from your testnet deployment before running the
commands.

`NEW_WASM_HASH` is the 64-character hex Wasm hash of a replacement contract
build, as returned by `stellar contract upload` or computed from the release
`.wasm` file.

## Initialize

Normally the deploy script initializes both contracts atomically during
deployment with `__constructor`. Use `init` only for a contract deployed
without a constructor and not yet initialized. The address passed as `--admin`
must match the signing identity:

```sh
stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- init --admin "$ADMIN_ADDRESS"

stellar contract invoke --id "$REGISTRY_ID" --source "$ADMIN" --network "$NETWORK" \
  -- init --admin "$ADMIN_ADDRESS"
```

## Register an NGO

The NGO owner must sign both commands: set `--source` to the owner's identity
and pass the same address as `--owner`. A fresh entry starts unverified. Names
must be at most 200 bytes, contain at least one visible character, contain no
control characters, and remain unique after trimming and ignoring case.
`update_name` follows the same rules and is rejected once the NGO is verified.

```sh
stellar contract invoke --id "$REGISTRY_ID" --source "$NGO" --network "$NETWORK" \
  -- register --owner "$NGO_ADDRESS" --name "Example NGO"

stellar contract invoke --id "$REGISTRY_ID" --source "$NGO" --network "$NETWORK" \
  -- update_name --owner "$NGO_ADDRESS" --name "Example NGO Updated"
```

## Manage registry approvers

Only the registry admin can add or remove an approver, so the admin identity
signs `add_approver` and `remove_approver`. `list_approvers` is a read-only view
and requires no signature; `--send=no` only simulates the call. The admin can
always approve NGOs even when it is not in the approver list.

```sh
stellar contract invoke --id "$REGISTRY_ID" --source "$ADMIN" --network "$NETWORK" \
  -- add_approver --approver "$APPROVER_ADDRESS"

stellar contract invoke --id "$REGISTRY_ID" --source "$ADMIN" --network "$NETWORK" \
  -- remove_approver --approver "$APPROVER_ADDRESS"

stellar contract invoke --id "$REGISTRY_ID" --source "$ADMIN" --network "$NETWORK" --send=no \
  -- list_approvers
```

## Approve a registered NGO

The NGO must already be registered. The admin or an authorized registry
approver signs the request; set `--source` to that approver's identity and
`--approver` to its address:

```sh
stellar contract invoke --id "$REGISTRY_ID" --source "$ADMIN" --network "$NETWORK" \
  -- approve_ngo --approver "$ADMIN_ADDRESS" --ngo_owner "$NGO_ADDRESS"
```

## Pause or resume NGO registrations

Only the registry admin signs these calls. Pausing blocks new `register` calls
while all other registry operations continue to work. Registrations must be
paused before `resume_registrations` is called; resuming reopens new
applications.

```sh
stellar contract invoke --id "$REGISTRY_ID" --source "$ADMIN" --network "$NETWORK" \
  -- pause_registrations

stellar contract invoke --id "$REGISTRY_ID" --source "$ADMIN" --network "$NETWORK" \
  -- resume_registrations
```

## Set and renew verification expiry

Only the registry admin can set the verification period or renew an entry, so
both commands are signed by the admin. `seconds` is added to the current ledger
timestamp when an NGO is approved or renewed; `0` disables expiry for future
approvals. Changing the period does not update existing expiry timestamps until
those entries are renewed. `renew_ngo` extends an already approved NGO
(including an expired one) by the configured period, but fails if no period is
set or the NGO is not verified.

```sh
stellar contract invoke --id "$REGISTRY_ID" --source "$ADMIN" --network "$NETWORK" \
  -- set_verify_period --seconds 31536000

stellar contract invoke --id "$REGISTRY_ID" --source "$ADMIN" --network "$NETWORK" \
  -- renew_ngo --ngo_owner "$NGO_ADDRESS"
```

## Edit an NGO profile

The registered NGO owner must sign these updates (`--source "$NGO"` matching
`--owner "$NGO_ADDRESS"`). `set_categories` takes a `u32` bitmask of category
flags (for example `3` for health + education) and can only be called while the
NGO is unverified. `set_metadata_uri` and `set_country_code` take optional
strings (pass an ISO 3166-1 alpha-2 code such as `NG`, or omit the optional
flag to clear the value):

```sh
stellar contract invoke --id "$REGISTRY_ID" --source "$NGO" --network "$NETWORK" \
  -- set_metadata_uri --owner "$NGO_ADDRESS" --metadata_uri "https://example.org/about"

stellar contract invoke --id "$REGISTRY_ID" --source "$NGO" --network "$NETWORK" \
  -- set_categories --owner "$NGO_ADDRESS" --categories 3

stellar contract invoke --id "$REGISTRY_ID" --source "$NGO" --network "$NETWORK" \
  -- set_country_code --owner "$NGO_ADDRESS" --code "NG"
```

## List registered NGOs

Read the total count or paginate registered NGO owner addresses from `ngo-registry` (read-only simulations; no transaction fee required):

```bash
# Total registered NGOs
stellar contract invoke --id "$REGISTRY_ID" --network "$NETWORK" \
  -- ngo_count

# Paginated list of NGO owner addresses (start, limit)
stellar contract invoke --id "$REGISTRY_ID" --network "$NETWORK" \
  -- list_ngos --start 0 --limit 20

# Paginated response including page metadata
stellar contract invoke --id "$REGISTRY_ID" --network "$NETWORK" \
  -- list_ngos_page --start 0 --limit 20
```

## Create a stream

The donor identity signs and funds the stream. `deposit` is in the token's
smallest units; `rate` is smallest units per second. Use a testnet token
contract ID for `TOKEN_ID`.

```sh
stellar contract invoke --id "$VAULT_ID" --source "$DONOR" --network "$NETWORK" \
  -- create_stream --donor "$DONOR_ADDRESS" --ngo "$NGO_ADDRESS" \
     --token "$TOKEN_ID" --deposit 100000000 --rate 1000
```

The call returns the new stream ID. Use that ID to withdraw from the stream.

## Read stream state

`get_stream` returns the full stream record, `pending_accrual` returns the gross
amount accrued so far, and `depletion_time` returns the ledger timestamp when
the balance reaches zero, or no timestamp if the stream will never deplete.
Replace `0` with the stream ID returned by `create_stream`.

These are read-only views: none requires authorization, so no account must
sign. The `--source` identity only provides the transaction source for
simulation, and `--send=no` prevents the CLI from submitting a transaction.

```sh
stellar contract invoke --id "$VAULT_ID" --source "$DONOR" --network "$NETWORK" --send=no \
  -- get_stream --stream_id 0

stellar contract invoke --id "$VAULT_ID" --source "$DONOR" --network "$NETWORK" --send=no \
  -- pending_accrual --stream_id 0

stellar contract invoke --id "$VAULT_ID" --source "$DONOR" --network "$NETWORK" --send=no \
  -- depletion_time --stream_id 0
```

## Withdraw accrued funds

The NGO identity associated with the stream must sign:

```sh
stellar contract invoke --id "$VAULT_ID" --source "$NGO" --network "$NETWORK" \
  -- withdraw --stream_id 0
```

## Keep storage alive

`bump_stream_ttl` bumps a stream's persistent-storage TTL in `donation-vault`,
and `bump_ngo_ttl` bumps a registered NGO entry's storage TTL in `ngo-registry`.
Neither call changes contract state or requires contract authorization, so
anyone can submit them: `--source` only needs to be any funded identity to
sign and pay the transaction fee (here `$DONOR` is used as an example).
Replace `0` with the stream ID to extend.

```sh
stellar contract invoke --id "$VAULT_ID" --source "$DONOR" --network "$NETWORK" \
  -- bump_stream_ttl --stream_id 0

stellar contract invoke --id "$REGISTRY_ID" --source "$DONOR" --network "$NETWORK" \
  -- bump_ngo_ttl --owner "$NGO_ADDRESS"
```

## Set or read an NGO payout address

An NGO can redirect future withdrawals to a separate payout address. The NGO
identity (`--source "$NGO"` matching `--ngo "$NGO_ADDRESS"`) must sign
`set_payout_address`. Replace `REPLACE_WITH_PAYOUT_ADDRESS` with the destination
`G...` address:

```sh
stellar contract invoke --id "$VAULT_ID" --source "$NGO" --network "$NETWORK" \
  -- set_payout_address --ngo "$NGO_ADDRESS" --payout_address "REPLACE_WITH_PAYOUT_ADDRESS"
```

`payout_address` is a read-only view that returns the configured payout address
(or `null` if none is set). It requires no authorization, so no account must
sign; `--source` only provides the transaction source for simulation, and
`--send=no` prevents submitting a transaction:

```sh
stellar contract invoke --id "$VAULT_ID" --source "$NGO" --network "$NETWORK" --send=no \
  -- payout_address --ngo "$NGO_ADDRESS"
```

## Pause or resume the vault

Only the vault admin can pause or unpause it:

```sh
stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- pause

stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- unpause
```

## Read vault configuration

`get_config` returns all vault configuration parameters and cumulative totals in
one call, and `paused` returns whether the vault is currently paused. Both are
read-only views: neither requires authorization, so no account must sign. The
`--source` identity only provides the transaction source for simulation, and
`--send=no` prevents the CLI from submitting a transaction:

```sh
stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" --send=no \
  -- get_config

stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" --send=no \
  -- paused
```

## Change vault configuration

Configuration changes require the vault admin to sign (`--source "$ADMIN"`).
Set a treasury before setting a non-zero fee; fees are in basis points
(100 bps = 1% and the maximum is 1,000 bps).

```sh
stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- set_treasury --treasury "$TREASURY_ADDRESS"

stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- set_fee_bps --fee_bps 100

stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- set_min_deposit --min_deposit 1000000

stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- set_cancel_grace_ledgers --grace_ledgers 17280

stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- set_max_streams_per_donor --limit 10
```

`set_min_deposit` is in the token's smallest units. `set_cancel_grace_ledgers`
sets the cancellation grace window in ledgers (for example `17280` is roughly
one day), and `set_max_streams_per_donor` caps active streams per donor. To
check a function's argument names for your installed CLI version, append
`--help` after its name, for example `-- set_fee_bps --help`. For simulation
without submitting, add `--send=no` before `--`.

## Transfer the admin role

Both the vault and registry use the same two-step handshake. The current admin
must sign `propose_admin` and `cancel_admin_proposal`; the proposed admin must
sign `accept_admin`. The current admin remains in control until the proposed
admin accepts, and proposing the current admin fails. The examples below target
the registry; use `--id "$VAULT_ID"` for the vault.

Propose the change as the current admin:

```sh
stellar contract invoke --id "$REGISTRY_ID" --source "$ADMIN" --network "$NETWORK" \
  -- propose_admin --new_admin "$NEW_ADMIN_ADDRESS"
```

Accept it as the proposed admin:

```sh
stellar contract invoke --id "$REGISTRY_ID" --source "$NEW_ADMIN" --network "$NETWORK" \
  -- accept_admin
```

Or cancel the pending proposal as the current admin:

```sh
stellar contract invoke --id "$REGISTRY_ID" --source "$ADMIN" --network "$NETWORK" \
  -- cancel_admin_proposal
```

## Set per-token fees

Only the vault admin signs `set_token_fee_bps` and `clear_token_fee_bps`. The
override is in basis points, capped at 1,000, and a non-zero value requires a
configured treasury. Clearing it makes `$TOKEN_ID` fall back to the global
fee. `token_fee_bps` is a read-only view of the effective fee and requires no
signature; `--send=no` simulates it without submitting a transaction.

```sh
stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- set_token_fee_bps --token "$TOKEN_ID" --fee_bps 100

stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- clear_token_fee_bps --token "$TOKEN_ID"

stellar contract invoke --id "$VAULT_ID" --source "$DONOR" --network "$NETWORK" --send=no \
  -- token_fee_bps --token "$TOKEN_ID"
```

## Set stream limits

Only the vault admin can set these limits. They are off until configured:
`set_max_rate` caps the per-second rate used by `create_stream` and
`modify_rate`, `set_min_duration` sets the shortest allowed time to depletion
in seconds (`0` disables the check), and `set_max_deposit_per_stream` caps a
stream's initial deposit and post-top-up balance. Rate and deposit caps must be
positive.

```sh
stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- set_max_rate --max_rate 1000

stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- set_min_duration --min_duration 60

stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- set_max_deposit_per_stream --max_deposit 100000000
```

## Link or unlink the NGO registry

Only the vault admin can set or clear the registry. `set_registry` checks that
the address responds like an `ngo-registry` contract and keeps the previous
registry if the check fails. Clearing the registry disables NGO verification
for subsequent streams.

```sh
stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- set_registry --registry "$REGISTRY_ID"

stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- clear_registry
```

## Transfer an NGO to a new owner

Moving a registered NGO to a new owner address is a two-step handshake on
`ngo-registry` that preserves the NGO's verification status:

1. **Propose the transfer** — the current NGO owner must sign (`--source "$NGO"`).
2. **Accept the transfer** — the proposed new owner must sign (`--source "$NEW_NGO"`).

```sh
export NEW_NGO=new-ngo-testnet
export NEW_NGO_ADDRESS="$(stellar keys address "$NEW_NGO")"

# Step 1: Current NGO owner proposes the transfer
stellar contract invoke --id "$REGISTRY_ID" --source "$NGO" --network "$NETWORK" \
  -- propose_owner_transfer --current_owner "$NGO_ADDRESS" --new_owner "$NEW_NGO_ADDRESS"

# Step 2: Proposed new owner accepts the transfer
stellar contract invoke --id "$REGISTRY_ID" --source "$NEW_NGO" --network "$NETWORK" \
  -- accept_owner_transfer --old_owner "$NGO_ADDRESS" --new_owner "$NEW_NGO_ADDRESS"
```

## Renounce the vault admin role

> **Warning:** `renounce_admin` is **permanent and cannot be undone**. Once
> confirmed, the admin key and any pending admin proposal are removed and every
> admin-gated operation on `donation-vault` (pausing, fee and limit changes,
> registry updates, surplus sweeps, and contract upgrades) is permanently
> disabled.

The current vault admin must sign (`--source "$ADMIN"`):

```sh
stellar contract invoke --id "$VAULT_ID" --source "$ADMIN" --network "$NETWORK" \
  -- renounce_admin
```
