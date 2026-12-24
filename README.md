# SysRegister

![License: FSL-1.1-Apache-2.0](https://img.shields.io/badge/license-FSL--1.1--Apache--2.0-blue)
![SDK License: Apache-2.0](https://img.shields.io/badge/SDK%20license-Apache--2.0-green)
![Rust 1.99.1](https://img.shields.io/badge/Rust-1.99.1-orange)
![TypeScript SDK 0.1.2](https://img.shields.io/badge/TypeScript%20SDK-0.1.2-3178C6)
![npm @sysregister/sdk](https://img.shields.io/npm/v/@sysregister/sdk?label=%40sysregister%2Fsdk)
![Python SDK 0.1.2](https://img.shields.io/badge/Python%20SDK-0.1.2-3776AB)
![PyPI sysregister](https://img.shields.io/pypi/v/sysregister?label=sysregister)
![MCP 0.1.2](https://img.shields.io/badge/MCP-0.1.2-purple)
![npm @sysregister/mcp](https://img.shields.io/npm/v/@sysregister/mcp?label=%40sysregister%2Fmcp)
![Contract v24](https://img.shields.io/badge/contract-v24-green)
![CI](https://github.com/Jowgik/SysRegister/actions/workflows/codeql.yml/badge.svg)
![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/Jowgik/SysRegister/badge)
![Security Policy](https://img.shields.io/badge/security-policy-green)
![Docs](https://img.shields.io/badge/docs-docs.sysregister.com-blue)
![GitHub stars](https://img.shields.io/github/stars/Jowgik/SysRegister?style=social)

**The enforced system of record.**

SysRegister keeps application records through one typed, signed write path. You declare your kinds, connect a client with a secret key, and write through the SDK. Every act is checked against your declarations and applied whole or refused whole with a code. Facts are append-only, history is sealed, and reads come from the record the engine wrote.

- **Declared kinds, not tables.** A kind declares its atom (entity, membership, operation, transaction, trigger, agent), facts, states, steps, limits, links and rules.
- **One atomic act, one or a mixed set of primitives.** A write names an operation, or a mixed set of unit primitives across units, and one trigger. The writer checks every operation's grant, kinds, types, limits, rules and states, then applies the whole act or writes a refusal transaction.
- **Refusals are records.** A refused write moves nothing and carries its refusal code, transaction, agent and reason.
- **Deterministic replay.** Every wall has one sequence; stored commands replay to the same rows and roots.
- **Tamper-evident history.** Rows carry tags under wall keys, version chains carry unit history, and a separate sealer signs the wall head.
- **Isolation and privacy.** Walls are separate organizations; sensitive facts are stored as ciphertext under their own keys and can be erased by destroying the key.
- **One writer per wall.** Serial ordering per wall gives deterministic results and horizontal scale across walls.

## Languages and stack

| Layer | Language | Files |
| --- | --- | --- |
| Engine, store, writer, sealer, front server and CLI | Rust 1.99.1 | `crates/` |
| TypeScript SDK `@sysregister/sdk` | TypeScript | `js/` |
| Python SDK `sysregister` | Python 3.11+ | `python/` |
| Wire contract | JSON | `spec/contract.json` |
| Storage | PostgreSQL 17.11 and an S3-compatible object-lock head store | `crates/store/`, `crates/seal/` |

## Architecture

```mermaid
flowchart LR
  App[Application] --> SDK[TypeScript or Python SDK]
  SDK -->|signed command| Front[Front server]
  Front --> Writer[Wall writer]
  Writer --> Rules[Kinds, rules and grant gate]
  Writer --> Engine[Act, units and records]
  Engine --> PG[(PostgreSQL)]
  Engine --> Record[Append-only record]
  Sealer[Sealer] -->|signs wall heads| Head[(Object-lock head store)]
  Record --> Head
```

The writer owns each wall's ordering and checks the whole act before anything is written. Enforcers sit in the engine, not in the caller:

| Layer | Owner | What it prevents |
| --- | --- | --- |
| E1 Origin | Signed commands | Callers without the product key |
| E2 Permission | Grant gate | Any operation called without its grant |
| E3 Rules | Kinds and writer | Facts, states, limits and rules a kind does not allow |
| E4 Row authenticity | Wall-key tags | Altered rows in the database |
| E5 Order and completeness | Version chains, Merkle root and sealer | Reordered, missing or rewritten history |

The hosted control plane, console and billing system are proprietary and live in a private repository.

## Start here

Read the [docs](https://docs.sysregister.com/), then follow the [Quickstart](https://docs.sysregister.com/pages/quickstart.html). The Quickstart creates a product, takes a sandbox key, declares a kind, deploys it, runs one applied act and one refused act, and reads the result back.

```ts
import { readFileSync } from "node:fs";
import { sreg } from "@sysregister/sdk";

const db = sreg({
  url: "https://<product-id>.sysregister.com",
  secretKey: process.env.SREG_SECRET_KEY!,
});

await db.deploy(readFileSync("definitions.json", "utf8"), "sandbox");
await db.kind("Note").start({ status: "draft" });      // applied
await db.kind("Note").start({ status: "not-a-draft" }); // refused with a code
```

```python
import os
import sysregister

db = sysregister.sreg(
    url="https://<product-id>.sysregister.com",
    secret_key=os.environ["SREG_SECRET_KEY"],
)

db.deploy(open("definitions.json", encoding="utf-8").read(), "sandbox")
db.kind("Note").start({"status": "draft"})      # applied
db.kind("Note").start({"status": "not-a-draft"}) # refused with a code
```

The SDK packages are published at version 0.1.2: `@sysregister/sdk` and `@sysregister/mcp` on npm, and `sysregister` on PyPI. This repository also carries their source snapshots under `js/` and `python/`.

## What is in this repository

| Path | What it holds | License | License file |
| --- | --- | --- | --- |
| `crates/` | SysRegister engine core: atoms, unit kinds, writer, store, seal, sealer, front server and CLI | FSL-1.1-Apache-2.0 | `LICENSE`, each `crates/*/LICENSE` |
| `tests/` | Engine bars, compile proof, fixtures and tests | FSL-1.1-Apache-2.0 | `tests/LICENSE`, each `tests/*/LICENSE` |
| `js/` | TypeScript SDK `@sysregister/sdk` | Apache-2.0 | `js/LICENSE` |
| `python/` | Python SDK `sysregister` | Apache-2.0 | `python/LICENSE` |
| `spec/` | Wire contract the release was built against | Apache-2.0 | `spec/LICENSE` |
| `examples/` | Runnable starters | Apache-2.0 | `examples/LICENSE`, `examples/note/LICENSE` |
| `docs/` | Public engine design notes | FSL-1.1-Apache-2.0 | `docs/LICENSE` |
| `engine/` | Engine core overview | FSL-1.1-Apache-2.0 | `engine/LICENSE` |

## Documentation

- [Quickstart](https://docs.sysregister.com/pages/quickstart.html): one product, one kind, one applied act, one refused act.
- [How SysRegister works](https://docs.sysregister.com/pages/how-it-works.html): the record, acts, seals and grants.
- [Definitions](https://docs.sysregister.com/pages/definitions.html): kinds, facts, limits, states and rules.
- [TypeScript SDK](https://docs.sysregister.com/pages/sdk-typescript.html) and [Python SDK](https://docs.sysregister.com/pages/sdk-python.html): every client call and error.
- [Refusals](https://docs.sysregister.com/pages/refusals.html): every refusal code and what to do next.
- [API reference](https://docs.sysregister.com/pages/api-reference.html): the wire routes and bodies.
- [Changelog](https://docs.sysregister.com/pages/changelog.html): SDK, client and contract changes.
- [Console](https://console.sysregister.com): create a product, take a sandbox key and read the record.
- [SysRegister site](https://sysregister.com): product overview and pricing.
- [Connect](CONNECT.md): install SDKs or local MCP and make the first request.
- [Integration guides](docs/integrate/getting-started.md): getting started, controls, frameworks and MCP.
- [Contributing](CONTRIBUTING.md), [Security](SECURITY.md), [Code of Conduct](CODE_OF_CONDUCT.md), [Support](SUPPORT.md) and [Governance](GOVERNANCE.md).
- [Security and OpenSSF alignment](docs/security.md) and [Release process](docs/releases.md).

## Build and test

The engine is a Rust workspace (`cargo` with the pinned toolchain in `rust-toolchain.toml`). Its tests use Postgres 17.11 and the build uses the workspace lints in `Cargo.toml` and `clippy.toml`.

```sh
cargo build --locked
cargo test --locked --workspace
```

The SDKs have their own test suites under `js/` and `python/`. See the [engine README](engine/README.md) for the engine core.

## License

- The engine core under `crates/`, `tests/`, `docs/` and `engine/` is licensed under the [Functional Source License, Version 1.1, Apache 2.0 Future License](LICENSE-FSL-1.1-Apache-2.0.md) (`FSL-1.1-Apache-2.0`). Each released version converts to Apache-2.0 two years after its release date.
- The TypeScript and Python SDKs, the contract under `spec/` and the examples are licensed under [Apache-2.0](js/LICENSE).
- [LICENSING.md](LICENSING.md) is the one map of every path and its license.

Copyright 2026 Jowgik, Inc.
