# Security Policy

Date: written 2026-12-24, last changed 2026-12-24.
Summary: Supported versions, private vulnerability reporting, scope and security controls for SysRegister.
Why it exists: One coordinated vulnerability disclosure path for the public repository.

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.x | Yes |
| Older versions | No |

## Reporting a vulnerability

Do not open a public issue. Report vulnerabilities privately through GitHub Security Advisories:

https://github.com/Jowgik/SysRegister/security/advisories/new

Include the affected path or package, version, reproduction, impact and any suggested fix. Maintainers review the report in the private advisory, coordinate a fix and publish an advisory when the fix is available.

## Scope

In scope: the engine crates, store, writer, sealer, front server, CLI, TypeScript SDK, Python SDK, local MCP package, contract files and examples in this repository.

Out of scope: account compromise through a leaked developer key, third-party services, and reports requiring a compromised local machine.

## Security controls

- Commits and tags are signed with gitsign X.509 keyless signing.
- Release artifacts use Cosign with SHA-512 and a public transparency log.
- Release artifacts carry a CycloneDX SBOM.
- Dependencies use lockfiles and exact version pins for critical crates and packages.
- Sensitive facts are encrypted under per-value keys; erasure destroys the key.
- TLS 1.2 or later is required for network connections.
- Security review follows the OpenSSF guides and OSPS Baseline controls documented in [docs/security.md](docs/security.md).

## Disclosure

Maintainers coordinate disclosure through GitHub Security Advisories. Credit is offered unless the reporter requests anonymity.
