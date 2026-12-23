# Guidance, grants and controls

Date: written 2026-12-24, last changed 2026-12-24.
Summary: How SysRegister enforces grants, kind rules, declarations and privacy controls.
Why it exists: Developer reference for the controls the engine enforces.

## Declarations and rules

A kind declares its atom, facts, states, steps, limits, links and rules. The writer checks every operation's grant, kind, type, limit, rule and state before writing.

## Grants

Operations run only under a grant that reaches the wall and covers the operation. A grant wider than the giver's own grant is refused. An agent without a read grant covering the wall is refused whole-wall reads with JG1032.

## Refusals

Every refusal has a code, transaction, agent and reason. A refused act writes a refusal transaction and changes no state. Readers can filter refusal codes from the refusals page.

## Privacy and erasure

Sensitive facts are stored as ciphertext under per-value keys. Erasure destroys the owning wall keys and leaves tombstones and audit records. Request logs and telemetry omit fact values.

## Identity and sessions

Products are isolated organizations. App users sign in through issuer tokens and device keys; keys can be scoped, expired, rotated or ended. Ending a key stops future acts by that key.
