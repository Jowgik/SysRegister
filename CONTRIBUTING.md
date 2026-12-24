# Contributing to SysRegister

Thanks for your interest in SysRegister. Contributions of every size are welcome: bug reports, documentation fixes, SDK improvements, examples and carefully scoped engine changes.

SysRegister is a transactional record engine with a strict write path, so some changes need more care than others. Changes to schemas, grants, the writer, storage or the seal affect every product running on the engine. This guide explains how we work and what reviewers look for.

## Quick links

| Resource | Where |
| --- | --- |
| Repository | https://github.com/Jowgik/SysRegister |
| Documentation | https://docs.sysregister.com/ |
| Connection guide | [CONNECT.md](CONNECT.md) |
| Integration notes | [docs/integrate/getting-started.md](docs/integrate/getting-started.md) |
| Security policy | [SECURITY.md](SECURITY.md) |
| Support | [SUPPORT.md](SUPPORT.md) |
| Governance | [GOVERNANCE.md](GOVERNANCE.md) |
| Code of Conduct | [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) |
| Issues | https://github.com/Jowgik/SysRegister/issues |

Please read the [Code of Conduct](CODE_OF_CONDUCT.md) before participating.

## Ways to help

You do not need to write engine code to make a useful contribution.

| Contribution | Examples |
| --- | --- |
| Report a bug | A failed build, a test that reproduces a refusal, or an incorrect answer from an SDK call. Include steps, versions and the exact output. |
| Improve documentation | Correct an example, clarify a refusal code, or add a missing SDK or MCP walkthrough. |
| Improve SDKs and MCP | TypeScript or Python client fixes, MCP tool descriptions, error decoding, examples. |
| Add examples | Small applications that show a real use of kinds, rules, grants or history. |
| Review changes | Reproduce bugs, read pull requests and comment on edge cases. |
| Improve the engine | Changes under `crates/` and `tests/` that keep the write path typed, deterministic and sealed. |

For larger engine changes or new features, open an issue first so the API and storage impact can be discussed before code is written. Security reports should follow [SECURITY.md](SECURITY.md) instead of opening a public issue.

## License and sign-off

SysRegister uses a split license as described in [LICENSING.md](LICENSING.md). Engine code, tests and engine documentation under `crates/`, `tests/`, `docs/` and `engine/` use FSL-1.1-Apache-2.0. The SDKs, contract snapshots, examples and public integration notes use Apache-2.0. By contributing, you agree that your changes are provided under the license covering the files you modify.

We require a Developer Certificate of Origin sign-off on every commit. Signing off means you wrote the change or have the right to submit it under the project license. Add it with `git commit -s`:

```sh
git commit -s -m "scope: short summary"
```

The sign-off uses your Git author name and email. Signed-off commits are checked on pull requests.

## Development setup

The engine is a Rust workspace. The repository pins the Rust toolchain in `rust-toolchain.toml`; PostgreSQL 17.11 is required for the full test suite and integration harnesses.

```sh
git clone https://github.com/Jowgik/SysRegister.git
cd SysRegister
cargo build --locked
```

For focused work, run the package or test binary you are changing rather than the whole workspace. Before opening a pull request, run the checks that cover your change:

```sh
cargo test --locked --workspace
```

TypeScript SDK changes:

```sh
cd js
npm ci --engine-strict
npm test
```

Python SDK changes:

```sh
cd python
python -m pytest
```

MCP changes live in the engine release tree; run that package's test command before changing tool behavior.

Some tests need PostgreSQL, MinIO and the signed front stack. Those are started by the repository's test harness on a build machine. If you are changing a test that needs that stack, describe the environment in the pull request and include the output of the relevant check.

## Branches and pull requests

The branch flow separates feature work, integration, verification and deployment:

| Branch | Purpose |
| --- | --- |
| `feature/<feature-name>` | One feature or fix, branched from `development`; the name states the feature exactly |
| `development` | Integration line for accepted feature branches |
| `qa` | Release-candidate verification; the full green suite runs here |
| `deploy/<version>` | Version deployment branch for signed packages, SDKs, MCP and release artifacts |
| `main` | Latest stable release; always the current stable version |

Work starts on a `feature/<feature-name>` branch cut from `development`. When the feature is ready and reviewed it merges into `development`. A release candidate moves from `development` to `qa`, where the full green suite runs. When the suite meets its record, the candidate moves to `deploy/<version>` for the release build, SDK and MCP publishing. After the release is published and verified, the deploy branch merges into `main`, which always holds the latest stable version. Security fixes use a feature branch and follow the same path; urgent fixes branch from the affected release in `qa` or `deploy/<version>` and merge back to `development` and `main` after review.

Open normal pull requests against `development`. Do not open feature work directly against `main`.

A useful pull request explains the problem, the shape of the change and the checks that ran. Keep unrelated refactors out of the same change. If compatibility or stored format changes, say so explicitly and link the design or migration notes.

## Code expectations

The engine favors explicit, typed Rust over convenience shortcuts. Reviewers look for:

- Results and typed failures instead of panics or silent defaults.
- One owner for each value or rule rather than repeated constants and duplicate code paths.
- Exhaustive matches on closed sets of cases.
- Tests for new behavior and regression tests for bugs.
- Append-only records and migrations that keep earlier data readable.
- No credentials, customer data or private keys in commits or test fixtures.

For SDKs and documentation, the same ideas apply in smaller form: typed errors, clear examples and no hidden fallbacks.

## Review

Maintainers review correctness, compatibility, tests, security and license implications. A pull request lands after required checks pass and review comments are resolved. For engine changes we may ask for a narrower change or an additional test before merging.

Thank you for helping make SysRegister safer and easier to use.
