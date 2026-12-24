# Release process

SysRegister publishes engine packages, SDKs and the local MCP package from a clean commit. A release is complete when its artifacts can be verified from the public key and its registry versions match the changelog.

## Before publishing

| Step | Check |
| --- | --- |
| Branch and commit | Work from the intended release branch and record the exact commit SHA. |
| Engine checks | Engine lint, compile, bans, compile proof and test suite have records for the release commit. |
| Package tests | The TypeScript and Python SDK suites and the MCP tests pass for the same commit. |
| Versions | Package manifests and changelog carry the release version. |
| Clean tree | The checkout has no uncommitted changes; packages are built from HEAD. |

## Build and sign

Each package is built into a fresh output directory:

```sh
scripts/release/npm.sh typescript <output-folder>
scripts/release/npm.sh mcp <output-folder>
scripts/release/python.sh <output-folder>
```

Each folder contains the package, a CycloneDX `cdx.json` bill, and a `.sigstore.json` bundle for both the package and bill. The folder receives its final name only after the signatures verify. Signing uses Cosign with the P-521 release key, SHA-512 digest and public transparency log.

## Publish

Publish in dependency order: TypeScript SDK first, then local MCP, then Python. The MCP package depends on the matching SDK version, so publishing it first fails. After each publish, confirm the registry version, install it in a clean environment and verify a signature with the public key.

## Current released packages

Version 0.1.2 was published on 2026-12-24:

- `@sysregister/sdk` 0.1.2 on npm
- `@sysregister/mcp` 0.1.2 on npm
- `sysregister` 0.1.2 on PyPI

## Secrets and access

Release signing uses the GitHub `release` environment for Cosign secrets and the public key variable. Registry publishing uses the npm publisher account and a PyPI API token or trusted publisher. Private keys, passphrases and tokens stay outside the repository and are never written to logs or committed. Trusted publishing for npm and PyPI is the preferred setup for future automated releases.

A failed signature, missing bill, failed package test or missing engine record blocks publication. If a published version has a metadata or packaging problem, do not overwrite it; publish a new patch version with a changelog entry explaining the change.
