# Changelog

All notable changes to SysRegister are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project aims to follow semantic versioning for public SDK packages.

## [Unreleased]

### Added

- Expanded repository documentation: connection guide, integration notes for frameworks and MCP, contributor and security guidance, governance, support and release process.
- OpenSSF-aligned workflows for CodeQL, dependency review and OpenSSF Scorecard.
- Public security self-assessment in [docs/security.md](docs/security.md).

## [0.1.2] - 2026-12-24

### Published

- `@sysregister/sdk` 0.1.2 on npm.
- `@sysregister/mcp` 0.1.2 on npm.
- `sysregister` 0.1.2 on PyPI.

### Changed

- Package descriptions now use product wording: the TypeScript SDK as the client for the enforced system of record, the Python SDK in the same terms, and the MCP package as the server for defining, deploying and using SysRegister products from AI coding agents.
- The Python wheel includes the README as its long description and links the documentation, homepage and repository from the PyPI page.
- Release packages carry signed CycloneDX bills and Cosign signatures from the project's P-521 release key.

## [0.1.1] - 2026-12-24

### Published

- Initial `@sysregister/sdk`, `@sysregister/mcp` and `sysregister` packages.

## [0.1.0]

### Added

- Initial SDKs, contract snapshot, examples and engine core split in the public repository.

[Unreleased]: https://github.com/Jowgik/SysRegister/compare/main...development
[0.1.2]: https://github.com/Jowgik/SysRegister/releases/tag/v0.1.2
[0.1.1]: https://github.com/Jowgik/SysRegister/releases/tag/v0.1.1
