# SysRegister

**The enforced system of record.**

SysRegister keeps application records through one typed, signed write path. You declare your kinds, connect a client with a secret key, and write through the SDK. Every act is checked against your declarations and applied whole or refused whole with a code. Facts are append-only, history is sealed, and reads come from the record the engine wrote.

- **Declared kinds, not tables.** A kind declares its atom (entity, membership, operation, transaction, trigger, agent), facts, states, steps, limits, links and rules.
- **One atomic act.** A write names one operation and one trigger; the writer checks kinds, types, limits, rules, grants and states, then applies the whole act or writes a refusal transaction.
- **Refusals are records.** A refused write moves nothing and carries its refusal code, transaction, agent and reason.
- **Deterministic replay.** Every wall has one sequence; stored commands replay to the same rows and roots.
- **Tamper-evident history.** Rows carry tags under wall keys, version chains carry unit history, and a separate sealer signs the wall head.
- **Isolation and privacy.** Walls are separate organizations; sensitive facts are stored as ciphertext under their own keys and can be erased by destroying the key.
- **One writer per wall.** Serial ordering per wall gives deterministic results and horizontal scale across walls.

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
await db.kind("Note").start({ status: "not-draft" });  // refused: JG079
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
db.kind("Note").start({"status": "not-draft"})  # refused: JG079
```

The SDK packages are in this repository under `js/` and `python/`; they are not yet published to npm or PyPI.

## What is in this repository

| Path | What it holds | License |
| --- | --- | --- |
| `crates/` | SysRegister engine core: atoms, unit kinds, writer, store, seal, sealer, front server and CLI | FSL-1.1-Apache-2.0 |
| `tests/` | Engine bars, compile proof, fixtures and tests | FSL-1.1-Apache-2.0 |
| `js/` | TypeScript SDK `@sysregister/sdk` | Apache-2.0 |
| `python/` | Python SDK `sysregister` | Apache-2.0 |
| `spec/` | Wire contract the release was built against | Apache-2.0 |
| `examples/` | Runnable starters | Apache-2.0 |

The hosted control plane, console and billing system are proprietary and live in a private repository.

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

## Build and test

The engine is a Rust workspace (`cargo` with the pinned toolchain in `rust-toolchain.toml`). Its tests use Postgres 17.11 and the build uses the workspace lints in `Cargo.toml` and `clippy.toml`.

```sh
cargo build --locked
cargo test --locked --workspace
```

The SDKs have their own test suites under `js/` and `python/`. See the [engine README](engine/README.md) for the engine core.

## License

- The engine core under `crates/` and `tests/` is licensed under the [Functional Source License, Version 1.1, Apache 2.0 Future License](LICENSE-FSL-1.1-Apache-2.0.md) (`FSL-1.1-Apache-2.0`). Each released version converts to Apache-2.0 two years after its release date.
- The TypeScript and Python SDKs, the contract under `spec/` and the examples are licensed under [Apache-2.0](js/LICENSE).
- [LICENSING.md](LICENSING.md) is the one map of every path and its license.

Copyright 2026 Jowgik, Inc.
