# Incident Response Runbook

Quick reference for StreamGive operators deciding between **pausing**, **rescuing/sweeping**, **upgrading**, or **doing nothing** during a token incident or contract bug.

## Decision Table

| Scenario / Symptom | Action | Exact Call(s) | Required Signer |
| --- | --- | --- | --- |
| Token contract compromised, frozen, or misbehaving; need to halt new inflows/withdrawals immediately | **Pause** the vault | `donation_vault.pause()` | Vault **Admin** |
| Single NGO misbehaving or no longer eligible for new funds | **Revoke** NGO in registry | `ngo_registry.revoke_ngo(approver, ngo_owner)` | Registry **Admin** or **Approver** |
| Spam / Sybil NGO registrations flooding the registry | **Pause** registry applications | `ngo_registry.pause_registrations()` | Registry **Admin** |
| Funds stuck in a stream because a token or recipient cannot receive normal withdrawals | **Pause + Rescue** stream | `donation_vault.pause()` then `donation_vault.rescue_stream(stream_id, recipient)` | Vault **Admin** |
| Uncommitted token surplus in vault (e.g. direct transfer or rounding dust) | **Sweep** surplus | `donation_vault.sweep_surplus(token)` or `sweep_surplus_to(token, to)` | Vault **Admin** |
| Confirmed contract logic bug requiring new WASM | **Upgrade** contract | `propose_upgrade(new_wasm_hash)` → wait `upgrade_delay` → `execute_upgrade()` (or `upgrade(new_wasm_hash)` if `upgrade_delay == 0`) | Vault or Registry **Admin** |
| Compromised admin key suspected | **Rotate** admin immediately | `propose_admin(new_admin)` then `new_admin` signs `accept_admin()` | Current **Admin**, then **Pending Admin** |
| False alarm, transient RPC/indexer lag, or normal donor `cancel_stream` | **Do nothing** | Read-only check (`paused()`, `get_stream(id)`, `surplus(token)`) | None (read-only) |

## Operational Notes

- **Donors can always exit during a pause:** `cancel_stream` and `cancel_streams` remain enabled even while `donation_vault` is paused, so donor funds are never trapped.
- **Rescuing a stream requires pause:** `rescue_stream` rejects calls unless `paused() == true`. Unpause with `donation_vault.unpause()` once the incident is resolved.
- **Upgrades with timelock:** Check `upgrade_delay()`. If non-zero, `propose_upgrade` starts the timelock and `cancel_upgrade()` can abort it before `execute_upgrade()` runs.
