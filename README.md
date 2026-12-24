# SysRegister

[![CodeQL](https://github.com/Jowgik/SysRegister/actions/workflows/codeql.yml/badge.svg)](https://github.com/Jowgik/SysRegister/actions/workflows/codeql.yml)
[![Security policy](https://img.shields.io/badge/security-policy-green)](SECURITY.md)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/Jowgik/SysRegister/badge)](https://scorecard.dev/viewer/?uri=github.com/Jowgik/SysRegister)
[![License: FSL-1.1-Apache-2.0](https://img.shields.io/badge/license-FSL--1.1--Apache--2.0-blue)](LICENSE)
[![SDK License: Apache-2.0](https://img.shields.io/badge/SDK%20license-Apache--2.0-green)](LICENSING.md)
[![Rust 1.99.1](https://img.shields.io/badge/Rust-1.99.1-orange)](rust-toolchain.toml)
[![TypeScript SDK](https://img.shields.io/npm/v/@sysregister/sdk?label=TypeScript%20SDK)](https://www.npmjs.com/package/@sysregister/sdk)
[![Python SDK](https://img.shields.io/pypi/v/sysregister?label=Python%20SDK)](https://pypi.org/project/sysregister/)
[![MCP server](https://img.shields.io/npm/v/@sysregister/mcp?label=MCP)](https://www.npmjs.com/package/@sysregister/mcp)
[![Docs](https://img.shields.io/badge/docs-docs.sysregister.com-blue)](https://docs.sysregister.com/)
[![GitHub stars](https://img.shields.io/github/stars/Jowgik/SysRegister?style=social)](https://github.com/Jowgik/SysRegister/stargazers)

**SysRegister is an enforced system of record for application data.** You declare the kinds your application uses, connect with a secret key, and write through the SDK. Every write is checked against your declarations and applied as one unit or refused as one unit with a code. Facts are append-only, history is sealed, and reads come from the record the engine wrote.

Most databases trust the application to keep its own rules. SysRegister moves those rules into the record path: kinds, facts, state transitions, limits, the writer and the seal all agree on what a valid write is. If a write does not fit, nothing changes and the refusal itself becomes part of the history.

SDKs 0.1.2 are published: `@sysregister/sdk` and `@sysregister/mcp` on npm, and `sysregister` on PyPI. The engine core, store, writer, sealer and front server stay in this repository.

## What makes it different

- **Declared kinds, not tables.** A kind declares its atom (entity, membership, operation, transaction, trigger or agent), facts, states, steps, limits, links and rules.
- **One atomic act, or a mixed set of primitives.** A write names one operation or a sorted set of unit primitives across units and one trigger. The writer checks every operation's grant, kinds, types, limits, rules and states, then applies the whole act or records a refusal.
- **Refusals are part of the record.** A refused write moves nothing and carries its code, transaction, agent and reason, so both applied and refused attempts can be audited later.
- **Deterministic replay.** Every wall has one sequence. Replaying stored commands in order produces the same rows and roots.
- **Tamper-evident history.** Rows carry tags under wall keys, version chains carry unit history, and a separate sealer signs each wall head into an object-lock head store.
- **Isolation and privacy.** Walls are separate organizations. Sensitive fact values are encrypted under per-value keys and can be erased by destroying the key.
- **One writer per wall.** Serial ordering per wall keeps results deterministic while different walls scale horizontally.

## Install and connect

For TypeScript or JavaScript:

```sh
npm install @sysregister/sdk
```

For Python 3.11 or newer:

```sh
pip install sysregister
```

For an AI coding agent using MCP over stdio:

```sh
npm install -g @sysregister/mcp
sreg-mcp
```

See [CONNECT.md](CONNECT.md) for environment variables, first requests and MCP client configuration. The hosted documentation at [docs.sysregister.com](https://docs.sysregister.com/) covers the API, kinds, grants, refusals, SDK calls and console.

## Quick example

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

## Where to start

| You want to | Go to |
| --- | --- |
| Try the SDK on a sandbox product | [CONNECT.md](CONNECT.md) and the [Quickstart](https://docs.sysregister.com/pages/quickstart.html) |
| Understand the record, seals and grants | [How SysRegister works](https://docs.sysregister.com/pages/how-it-works.html) |
| Read the API and refusal codes | [API reference](https://docs.sysregister.com/pages/api-reference.html) and [Refusals](https://docs.sysregister.com/pages/refusals.html) |
| Use an AI coding agent with MCP | [MCP integration](docs/integrate/mcp.md) |
| Review security or supply-chain controls | [Security](SECURITY.md) and [OpenSSF alignment](docs/security.md) |
| Contribute or run checks | [Contributing](CONTRIBUTING.md), [Governance](GOVERNANCE.md) and [Support](SUPPORT.md) |

## How it works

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

The writer owns each wall's ordering and checks the whole act before anything is written. Enforcers live in the engine rather than the caller:

| Layer | Owner | What it prevents |
| --- | --- | --- |
| E1 Origin | Signed commands | Callers without the product key |
| E2 Permission | Grant gate | Operations called without their grant |
| E3 Rules | Kinds and writer | Facts, states, limits and rules a kind does not allow |
| E4 Row authenticity | Wall-key tags | Altered rows in the database |
| E5 Order and completeness | Version chains, Merkle root and sealer | Reordered, missing or rewritten history |

The hosted control plane, console and billing system are proprietary and live in a private repository.

## What is in this repository

| Path | What it holds | License |
| --- | --- | --- |
| `crates/` | Engine core: atoms, unit kinds, writer, store, seal, sealer, front server and CLI | FSL-1.1-Apache-2.0 |
| `tests/` | Engine bars, compile proof, fixtures and tests | FSL-1.1-Apache-2.0 |
| `js/` | TypeScript SDK snapshot (`@sysregister/sdk`) | Apache-2.0 |
| `python/` | Python SDK snapshot (`sysregister`) | Apache-2.0 |
| `spec/` | Wire contract used by this snapshot | Apache-2.0 |
| `examples/` | Runnable starters | Apache-2.0 |
| `docs/` | Public design, integration and security notes | FSL-1.1-Apache-2.0 |
| `engine/` | Engine core overview | FSL-1.1-Apache-2.0 |

The published SDK packages are built from the engine release line; the copies under `js/` and `python/` in this repository are snapshots. See [LICENSING.md](LICENSING.md) for the full path-by-path license map.

## Documentation

- [Quickstart](https://docs.sysregister.com/pages/quickstart.html): one product, one kind, one applied act and one refused act.
- [How SysRegister works](https://docs.sysregister.com/pages/how-it-works.html): the record, acts, seals and grants.
- [Definitions](https://docs.sysregister.com/pages/definitions.html): kinds, facts, limits, states and rules.
- [TypeScript SDK](https://docs.sysregister.com/pages/sdk-typescript.html) and [Python SDK](https://docs.sysregister.com/pages/sdk-python.html): client calls and errors.
- [Refusals](https://docs.sysregister.com/pages/refusals.html): refusal codes and what they mean.
- [API reference](https://docs.sysregister.com/pages/api-reference.html): routes, headers and bodies.
- [Changelog](CHANGELOG.md) and the online [changelog](https://docs.sysregister.com/pages/changelog.html).
- [Connection guide](CONNECT.md), [getting started](docs/integrate/getting-started.md), [controls](docs/integrate/controls.md), [frameworks](docs/integrate/frameworks.md) and [MCP](docs/integrate/mcp.md).
- [Security policy](SECURITY.md), [OpenSSF alignment](docs/security.md) and [release process](docs/releases.md).
- [Contributing](CONTRIBUTING.md), [Governance](GOVERNANCE.md), [Support](SUPPORT.md) and [Code of Conduct](CODE_OF_CONDUCT.md).

## Build and test

The engine is a Rust workspace using the pinned toolchain in `rust-toolchain.toml`. Its tests use PostgreSQL 17.11 and the workspace lints in `Cargo.toml` and `clippy.toml`.

```sh
cargo build --locked
cargo test --locked --workspace
```

The SDKs have their own test suites under `js/` and `python/`. See the [engine README](engine/README.md) for engine internals.

## Branch flow

Feature work lives on `feature/<feature-name>` and merges into `development`. Release candidates move to `qa` for the full green suite, then to `deploy/<version>` for the release build, signed packages, SDK and MCP publication, and finally to `main`, which always holds the latest stable version. See [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/releases.md](docs/releases.md).

## Security and badges

Security reports go through GitHub Security Advisories as described in [SECURITY.md](SECURITY.md). The repository runs CodeQL, dependency review and OpenSSF Scorecard workflows. The [security notes](docs/security.md) map those controls and the gaps that remain. The OpenSSF Best Practices Badge requires project registration at bestpractices.dev; no OpenSSF Best Practices or Baseline badge is displayed until that project exists and its assessment is submitted. The package badges above read live versions from npm and PyPI, and the CodeQL and OpenSSF Scorecard badges read the configured workflows.

## License

- The engine core under `crates/`, `tests/`, `docs/` and `engine/` is licensed under the [Functional Source License, Version 1.1, Apache 2.0 Future License](LICENSE-FSL-1.1-Apache-2.0.md) (`FSL-1.1-Apache-2.0`). Each released version converts to Apache-2.0 two years after its release date.
- The TypeScript and Python SDKs, the contract under `spec/` and the examples are licensed under [Apache-2.0](js/LICENSE).
- [LICENSING.md](LICENSING.md) is the path-by-path map.

Copyright 2026 Jowgik, Inc.
