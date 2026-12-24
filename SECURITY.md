# Security Policy

SysRegister is a system of record. Its guarantees depend on signed writes, sealed history and careful key handling, so we take security reports seriously and appreciate responsible disclosure.

## Supported versions

| Version | Security support |
| --- | --- |
| `main` branch | Yes |
| 0.1.x releases | Yes, as patch releases |
| Older versions | No |

Security fixes are made on the current release line and backported when a supported version is affected. The SDKs, local MCP package, contract snapshots and engine crates in this repository are covered by this policy.

## Reporting a vulnerability

Please do not open a public GitHub issue for a security problem. Report it privately through GitHub Security Advisories:

https://github.com/Jowgik/SysRegister/security/advisories/new

A useful report includes the affected component (engine crate, front server, SDK, MCP package or example), the version or commit, reproduction steps or a proof of concept, and the impact you expect. If you have a suggested fix, include it or describe the direction. We will acknowledge the report in the private advisory, coordinate a fix, and publish an advisory once a fix is available. Credit is offered unless you ask to stay anonymous.

## Scope

Reports in scope include:

- A way to bypass command signatures, grant checks, kind rules, state transitions or limits.
- A way to alter stored rows or history without detection by the seal.
- Cross-wall or cross-product data access.
- Key leakage, weak key storage or predictable key generation.
- Vulnerabilities in the SDKs, MCP server or examples that expose keys or bypass validation.
- Supply-chain issues in this repository's workflows or release process.

Out of scope include account compromise caused by a leaked developer key, vulnerabilities in third-party services, missing hardening without a demonstrated impact, and reports that require a compromised local machine.

## Safe harbor

We will not pursue legal action against researchers who make a good-faith effort to avoid privacy violations and service disruption, do not access another user's data, report findings promptly, and give us reasonable time to fix before public disclosure.

## Security controls in this repository

| Control | How it works |
| --- | --- |
| Signed writes | Commands are signed by the product key and checked by the front and writer. |
| Grants and rules | Every operation is checked against the grant and the kind's declarations before anything is stored. |
| Append-only record | Rows carry wall-key tags, version chains and sealed wall heads. |
| Sensitive facts | Sensitive values are stored as ciphertext under per-value keys and erased by key destruction. |
| Signing | Commits and tags use gitsign keyless X.509 signing; release artifacts use Cosign with SHA-512 and the public transparency log. |
| Bills of materials | Release artifacts include CycloneDX SBOMs. |
| Static and supply-chain checks | CodeQL, dependency review and OpenSSF Scorecard workflows run in GitHub Actions. |

The fuller mapping to OpenSSF guidance, OSPS Baseline and planned improvements is in [docs/security.md](docs/security.md).

## Disclosure

Maintainers coordinate disclosure through GitHub Security Advisories and publish a changelog entry when a fix is released. Please do not disclose details publicly before a fix and advisory are available.
