# Grants, declarations and privacy controls

SysRegister enforces rules inside the record path. This page summarizes the main controls and where they are checked.

## Declarations and rules

Every kind declares its atom, facts, states, steps, limits, links and rules. Before a write is stored, the writer checks that the operation is granted, every fact matches its type, limits and current state, and every declared rule holds. An invalid act is refused as a whole.

## Grants

Each operation runs only under a grant that reaches the wall and covers the operation. A grant cannot be wider than the giver's own grant. An agent without a read grant covering the wall receives a whole-wall read refusal (JG1032). Grants can be narrowed to a kind or to selected facts.

## Refusals

Every refusal has a code, transaction, agent and reason. A refused act writes a refusal transaction and changes no state. Both applied and refused attempts can be read back, so an audit can see what was attempted as well as what changed.

## History and integrity

Rows carry tags under wall keys, version chains link unit history, and a separate sealer signs wall heads into an object-lock head store. Replay of stored commands produces the same record, and missing or reordered history is detected by the seal checks.

## Privacy and erasure

Sensitive facts are stored as ciphertext under per-value keys. Erasure destroys the owning wall keys and leaves tombstones and audit records so history remains verifiable. Request logs and telemetry omit fact values.

## Identity and sessions

Walls are separate organizations and products are isolated from one another. Application users sign in through issuer tokens and device keys. Keys can be scoped, expired, rotated or ended, and ending a key prevents future acts signed by it.

For the full API and refusal tables, see [docs.sysregister.com](https://docs.sysregister.com/).
