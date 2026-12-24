# Governance

SysRegister is maintained by Jowgik, Inc. The project is developed in public for the engine core and client libraries, while the hosted control plane, console and billing system remain proprietary.

## Roles

Jowgik, Inc. owns product direction, security response and release decisions. Maintainers are contributors trusted with issue triage, pull request review, branch management and release publication. Contributors propose changes through issues and pull requests. Everyone participating follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Decisions

Architecture and compatibility decisions are recorded in the engine's design and ADR notes and reflected in the contract and changelog. Small changes can be agreed in an issue or pull request. Changes to storage, signatures, grants, the writer or public contract deserve an issue first, with the compatibility impact written down.

Security decisions are coordinated privately when a report is involved, then published through GitHub Security Advisories. Release decisions follow the process in [docs/releases.md](docs/releases.md).

## Branches and releases

Feature work branches from `development` and is reviewed before merging. Release candidates move from `development` to `qa`, then `stable-release` and `main`. Security fixes may branch from the affected release line and are merged back into `development` and `main` once tested.

Published SDK and MCP versions are built from a clean commit, tested, billed with a CycloneDX SBOM and signed with Cosign. The changelog records every public release.

## Maintainer expectations

Maintainers keep review independent of commercial pressure, respond to security reports in private advisories, remove secrets or private data immediately if they are committed, and explain release or compatibility decisions in the repository when they affect users.

## Changes to governance

This document can change as the project grows. Significant changes are proposed in an issue or pull request and recorded in the changelog.
