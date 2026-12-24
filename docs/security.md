# Security and OpenSSF alignment

This page describes the security controls in the SysRegister repository and how they map to OpenSSF guidance. It is a working self-assessment, not a claim that every OpenSSF criterion is complete.

## Controls in place

| Area | What the repository does |
| --- | --- |
| Licensing | SPDX license declarations across the workspace and a path-by-path map in [LICENSING.md](../LICENSING.md). |
| Vulnerability reporting | Private GitHub Security Advisories through [SECURITY.md](../SECURITY.md), with a coordinated disclosure process. |
| Contributor sign-off | Developer Certificate of Origin sign-off on commits, described in [CONTRIBUTING.md](../CONTRIBUTING.md). |
| Commit and tag signing | Commits and tags are signed with gitsign keyless X.509 certificates. |
| Release signing | Release artifacts and CycloneDX bills are signed with Cosign using the project's P-521 key on SHA-512 with the public transparency log. |
| Bills of materials | Release artifacts carry CycloneDX SBOMs. |
| Dependencies | Lockfiles for Rust, TypeScript, Python and MCP packages; dependency versions pinned where compatibility or security requires it. |
| Transport | HTTPS with TLS 1.2 or later for network endpoints. |
| Data protection | Sensitive fact values are encrypted under per-value keys and erased by destroying the key; logs and telemetry omit fact values. |
| History integrity | Append-only rows, wall-key tags, version chains, Merkle roots and signed wall heads. |
| Automated checks | GitHub Actions workflows for CodeQL, dependency review and OpenSSF Scorecard. |
| Branch and release flow | Feature branches, integration branch, QA and release lines described in [CONTRIBUTING.md](../CONTRIBUTING.md) and [GOVERNANCE.md](../GOVERNANCE.md). |

## Badges and current status

The README shows badges for the workflows that exist in this repository: CodeQL, dependency review and OpenSSF Scorecard, plus live npm and PyPI package versions and the license. OpenSSF Scorecard is the OpenSSF check currently configured. The OpenSSF Best Practices Badge requires project registration at [bestpractices.dev](https://www.bestpractices.dev/); that registration and self-assessment are still pending, so no OpenSSF Best Practices or Baseline badge is shown. The same applies to SLSA provenance: it is planned, not claimed.

## OpenSSF guidance used

The repository follows or maps to these OpenSSF resources:

- Concise Guide for Developing More Secure Software
- Source Code Management Best Practices Guide
- Principles for Package Repository Security
- npm Best Practices Guide and Securing Coding Guide for Python
- OpenSSF Best Practices Badge Passing, Silver and Gold criteria
- OSPS Baseline controls
- OpenSSF Scorecard, SLSA provenance and CycloneDX SBOM guidance
- CRA Brief Guide for OSS Developers

## Open work

| Item | Status |
| --- | --- |
| OpenSSF Best Practices Badge registration and self-assessment | Pending project registration at bestpractices.dev |
| SLSA provenance attestation for release artifacts | Planned; current releases carry Cosign signatures and CycloneDX SBOMs |
| CRA control mapping and public gap list | Planned |
| Vulnerability response metrics and periodic access review | Planned |

## Reporting

Report vulnerabilities through [SECURITY.md](../SECURITY.md). Do not include keys, tokens, customer data or sensitive fact values in public issues or discussions.
