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
export VAULT_ID="REPLACE_WITH_DONATION_VAULT_CONTRACT_ID"
export REGISTRY_ID="REPLACE_WITH_NGO_REGISTRY_CONTRACT_ID"
export TOKEN_ID="REPLACE_WITH_TOKEN_CONTRACT_ID"

export ADMIN_ADDRESS="$(stellar keys address "$ADMIN")"
export DONOR_ADDRESS="$(stellar keys address "$DONOR")"
export NGO_ADDRESS="$(stellar keys address "$NGO")"
export TREASURY_ADDRESS="$(stellar keys address "$TREASURY")"
```

`--source` names a local Stellar CLI identity that can sign the required
authorization. Address arguments such as `--admin`, `--donor`, and `--ngo`
should be explicit `G...` addresses. Contract arguments such as `--registry`
and `--token` use `C...` contract IDs. Replace the `REPLACE_WITH_...` values
above with the contract IDs from your testnet deployment before running the
commands.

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

## Approve a registered NGO

The NGO must already be registered. The admin or an authorized registry
approver signs the request; set `--source` to that approver's identity and
`--approver` to its address:

```sh
stellar contract invoke --id "$REGISTRY_ID" --source "$ADMIN" --network "$NETWORK" \
  -- approve_ngo --approver "$ADMIN_ADDRESS" --ngo_owner "$NGO_ADDRESS"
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
  -- set_registry --registry "$REGISTRY_ID"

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
