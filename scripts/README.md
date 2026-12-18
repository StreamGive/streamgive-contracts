# Scripts

Operational scripts for building, checking, and deploying the StreamGive
contracts. Run every command from the repository root.

## Quick reference

| Script | Purpose | On-chain effect |
| --- | --- | --- |
| `scripts/check-wasm-size.sh` | Checks the release Wasm files against the size budgets configured in the script. | None. |
| `scripts/deploy-testnet.sh` | Builds, deploys, and initializes both contracts on Stellar testnet. | Deploys both contracts, initializes their admins, and applies any requested vault configuration. |
| `scripts/deploy-mainnet.sh` | Builds, deploys, and initializes both contracts on Stellar mainnet after explicit confirmation. | Deploys both contracts, initializes their admins, and applies the registry and any optional vault configuration. |
| `scripts/hooks/pre-commit` | Runs formatting and Clippy checks for staged contract changes. | None. |

## Shared prerequisites

- Rust with the `wasm32v1-none` target installed:
  `rustup target add wasm32v1-none`.
- The [`stellar` CLI](https://developers.stellar.org/docs/tools/cli).
- Node.js (`node`) for the deployment scripts.
- A funded Stellar CLI identity for deployments.

The deployment scripts check for these tools before building or sending any
transaction.

## Testnet first

Before any mainnet deployment:

1. Build the release Wasm and run `bash scripts/check-wasm-size.sh` to confirm
   both contracts fit their configured budgets.
2. Run `./scripts/deploy-testnet.sh`, using `STELLAR_REGISTRY_ADDRESS=auto` to
   exercise the full deployment and configuration path.
3. Confirm the printed admin and configuration output and the entry written to
   `deployments.json`, then smoke-test the deployed contracts on testnet.
4. Only then run `./scripts/deploy-mainnet.sh --confirm` with the same
   configuration shape. Pass `--allow-no-registry` only when intentionally
   deploying without a registry.

On-chain deployments cannot be undone, and mainnet transactions spend real
funds. `deploy-testnet.sh` requires `--force` to replace a recorded testnet
deployment, while `deploy-mainnet.sh` always refuses to overwrite one.

## `check-wasm-size.sh`

This script does not build the contracts. Run it after a release build:

```sh
cargo build --workspace --target wasm32v1-none --release
bash scripts/check-wasm-size.sh
```

It reads `target/wasm32v1-none/release/ngo_registry.wasm` and
`target/wasm32v1-none/release/donation_vault.wasm`, prints each size, and fails
if either file is missing or exceeds its budget in the script. It does not
change on-chain state.

## `deploy-testnet.sh`

Deploys both contracts to Stellar testnet, initializes each contract's admin
atomically through `__constructor`, applies optional vault configuration,
verifies the vault admin, and updates the top-level testnet entry in
`deployments.json`. A second run refuses to overwrite an existing testnet
entry unless `--force` is passed.

Required environment variable:

- `STELLAR_SOURCE_ACCOUNT`: funded testnet identity name used to sign and pay
  for transactions.

Optional environment variables:

- `STELLAR_ADMIN_ADDRESS`: admin address for both contracts. Defaults to the
  source account address. Use a human controlled wallet for anything beyond a
  throwaway deployment.
- `STELLAR_REGISTRY_ADDRESS`: existing registry address (`C...` or `G...`), or
  `auto` to point the vault at the newly deployed registry.
- `STELLAR_TREASURY_ADDRESS`: treasury address for protocol fees.
- `STELLAR_FEE_BPS`: protocol fee in basis points (`0` to `1000`). A value
  above `0` requires `STELLAR_TREASURY_ADDRESS`.
- `STELLAR_MIN_DEPOSIT`: minimum stream deposit in stroops.

Example:

```sh
STELLAR_SOURCE_ACCOUNT=my-testnet-identity \
STELLAR_ADMIN_ADDRESS=G... \
STELLAR_REGISTRY_ADDRESS=auto \
./scripts/deploy-testnet.sh
```

On-chain effects: uploads and deploys `ngo_registry` and `donation_vault`,
initializes both with `STELLAR_ADMIN_ADDRESS`, and may call `set_registry`,
`set_treasury`, `set_fee_bps`, and `set_min_deposit` on the new vault. It also
writes the new contract IDs and Wasm `SHA-256` hashes to `deployments.json`.

## `deploy-mainnet.sh`

Uses the same deployment flow as testnet, with stricter safeguards for the
Stellar Public network. The script requires `--confirm`, pins the Public
network passphrase, rejects a conflicting `STELLAR_NETWORK_PASSPHRASE`,
requires an explicit `G...` admin address, refuses to overwrite an existing
`mainnet` entry in `deployments.json`, and requires a registry configuration
unless `--allow-no-registry` is passed.

Required environment variables:

- `STELLAR_SOURCE_ACCOUNT`: funded mainnet identity name used to sign and pay
  for transactions.
- `STELLAR_ADMIN_ADDRESS`: mainnet admin wallet address (`G...`).
- `STELLAR_RPC_URL`: mainnet Soroban RPC endpoint.

Required on mainnet unless `--allow-no-registry` is passed:

- `STELLAR_REGISTRY_ADDRESS`: existing registry address (`C...` or `G...`), or
  `auto` to point the vault at the newly deployed registry.

Optional environment variables: `STELLAR_TREASURY_ADDRESS`,
`STELLAR_FEE_BPS` (`0` to `1000`, which requires a treasury when above `0`),
and `STELLAR_MIN_DEPOSIT` in stroops.

Run on testnet first with the same configuration shape, then complete the
[mainnet launch checklist](../docs/MAINNET_CHECKLIST.md) before using the real
network:

```sh
STELLAR_SOURCE_ACCOUNT=my-mainnet-identity \
STELLAR_ADMIN_ADDRESS=G... \
STELLAR_RPC_URL=https://<your-mainnet-rpc> \
STELLAR_REGISTRY_ADDRESS=auto \
./scripts/deploy-mainnet.sh --confirm
```

On-chain effects: uploads and deploys `ngo_registry` and `donation_vault`,
initializes both with `STELLAR_ADMIN_ADDRESS`, applies the registry and any
optional vault configuration, and writes the contract IDs and Wasm `SHA-256`
hashes under the `mainnet` key of `deployments.json`. Mainnet transactions
spend real funds and cannot be undone by running the script again.

## `hooks/pre-commit`

Runs local formatting and Clippy checks on staged contract changes. It never
sends transactions. See [`hooks/README.md`](hooks/README.md) for installation
and bypass details.
