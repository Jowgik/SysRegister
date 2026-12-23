# Contributing to SysRegister

Date: written 2026-12-24, last changed 2026-12-24.
Summary: How to propose changes, sign commits, run checks, follow the branch model and license terms.
Why it exists: One contributor guide for the public SysRegister repository.

## Before you start

Open an issue for a bug or design proposal before a large change. Security reports go through [SECURITY.md](SECURITY.md), never a public issue.

## Branch model

- `main` is the production and release history.
- `development` is the integration branch for accepted changes.
- `qa` is the release-candidate testing branch.
- `stable-release` is the stable release line.
- `nightly-release` is the nightly build line.
- Feature branches use `feature/<name>` and branch from `development`.

Open pull requests against `development`. Release promotion follows `development` to `qa`, `stable-release`, then `main`.

## Commits and sign-off

Every commit must be signed. Configure Git with the repository signing method:

```sh
git config --global gpg.x509.program gitsign
git config --global gpg.format x509
git config --global commit.gpgsign true
git config --global tag.gpgsign true
```

Add the Developer Certificate of Origin sign-off to every commit:

```sh
git commit -s -m "scope: concise change"
```

The sign-off certifies the Developer Certificate of Origin 1.1: https://developercertificate.org/

## Checks

Run the checks for the area you change:

```sh
cargo build --locked
cargo test --locked --workspace
```

For TypeScript SDK changes:

```sh
npm ci
npm test
```

For Python SDK changes:

```sh
python -m pytest
```

For MCP changes run the MCP package test command in the source package. New behavior needs a test. Do not remove existing checks.

## Licensing

By contributing, you agree that your contribution is licensed under the license that covers the path you changed, as mapped in [LICENSING.md](LICENSING.md). The engine core uses FSL-1.1-Apache-2.0. The SDKs, contract and examples use Apache-2.0.

## Review

Maintainers review correctness, compatibility, tests, security implications and license headers. A change lands only after required checks respond and the branch protection requirements are met.
