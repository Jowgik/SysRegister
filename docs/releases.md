# Release process

Date: written 2026-12-24, last changed: 2026-12-24.
Summary: Clean-tree build, test, SBOM, Cosign signature, registry publication and post-publish checks.
Why it exists: One release checklist for SDK, MCP and engine artifacts.

## Before publishing

1. Confirm the branch and exact commit SHA.
2. Confirm engine green record and package test results for the release commit.
3. Confirm the checkout is clean and the version in package manifests is the release version.
4. Build the package from HEAD into a new output directory.
5. Generate CycloneDX SBOM for the package.
6. Sign package and SBOM with Cosign SHA-512, verify both and confirm transparency log entries.
7. Publish the SDK first, then MCP and Python in the release order.
8. Verify registry install, version, checksum and SBOM/signature availability.
9. Record the release tag and changelog entry.

## Required secrets and tools

- Cosign 3.1.7 and gitsign 0.18.0
- Cosign P-521 release key and public log access
- npm organization access for `@sysregister` scope
- PyPI token and project access for `sysregister`
- Docker and engine build environment for green run

## No-deploy checks

A failed signature, missing SBOM, failed package test or missing green record blocks publication. Never publish from a dirty working tree or an unverified commit.
