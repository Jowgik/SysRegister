# Security and OpenSSF alignment

Date: written 2026-12-24, last changed: 2026-12-24.
Summary: Mapping of SysRegister security practice to OpenSSF Best Practices, OSPS Baseline, Scorecard, SBOM, SLSA and CRA guidance.
Why it exists: One OpenSSF alignment page for contributors and security reviewers.

## Adopted controls

- SPDX license declarations and path license map in LICENSING.md.
- Private vulnerability reporting and coordinated disclosure in SECURITY.md.
- Developer Certificate of Origin sign-off in CONTRIBUTING.md.
- Signed commits and tags with gitsign keyless X.509 signing.
- Signed release artifacts with Cosign SHA-512 and public transparency log.
- CycloneDX SBOM for release artifacts.
- Lockfiles and exact version pins for critical dependencies.
- HTTPS and TLS 1.2 or later for network communication.
- Branch model and protected release flow documented in CONTRIBUTING.md and GOVERNANCE.md.
- Automated supply-chain checks in GitHub workflows for Scorecard, CodeQL and dependency review where the repository supports them.
- Sensitive-fact encryption, key destruction erasure and audit records in the engine.

## OpenSSF references

- Concise Guide for Developing More Secure Software
- Source Code Management Best Practices Guide
- Principles for Package Repository Security
- npm Best Practices Guide and Securing Coding Guide for Python
- OpenSSF Best Practices Badge Passing, Silver and Gold criteria
- OSPS Baseline controls
- OpenSSF Scorecard, SLSA provenance and CycloneDX SBOM guidance
- CRA Brief Guide for OSS Developers

## Planned adoption

- OpenSSF Best Practices Badge self-assessment and submission.
- SLSA provenance attestation for release artifacts.
- CRA control mapping and public gap list.
- Vulnerability response metrics and periodic access review.

## Reporting

Use SECURITY.md for vulnerability reports. Do not include keys, tokens, customer data or sensitive fact values in issues.
