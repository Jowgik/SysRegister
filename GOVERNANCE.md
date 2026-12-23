# Governance

Date: written 2026-12-24, last changed 2026-12-24.
Summary: Decision ownership, maintainers, branch promotion and security releases.
Why it exists: One decision process for the public SysRegister repository.

## Decision owner

Jowgik, Inc. maintains SysRegister and makes final product, security and release decisions. Maintainers manage issues, pull requests, branches and releases.

## Design decisions

Architecture and compatibility decisions are recorded in the engine's ADR set and reflected in the public contract and release notes. Contract changes preserve compatibility rules described in the API reference.

## Change flow

Feature changes flow from `feature/<name>` into `development`, then `qa`, `stable-release` and `main`. Security fixes may branch from the affected release line and are merged back to `development` and `main`.

## Releases

Release artifacts are built from a clean commit, carry an SBOM, are signed with Cosign, and follow the release checklist in [docs/releases.md](docs/releases.md).

## Maintaining trust

Maintainers keep review independent of commercial pressure, publish security advisories through GitHub, and remove credentials or private data immediately if found in the repository.
