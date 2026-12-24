# Framework and language integrations

Date: written 2026-12-24, last changed 2026-12-24.
Summary: Supported SDKs and adapters for SysRegister, with status for each integration.
Why it exists: ZizkaDB-style integration matrix adapted to SysRegister's actual packages.

| Integration | Package | Status |
| --- | --- | --- |
| TypeScript SDK | `@sysregister/sdk` 0.1.2 | Supported; published on npm |
| Python SDK | `sysregister` 0.1.2 | Supported; published on PyPI |
| Local MCP server | `@sysregister/mcp` 0.1.2 | Supported over stdio; published on npm |
| REST HTTP API | Contract routes | Supported through SDKs and direct signed HTTP |
| Hosted MCP over streamable HTTP | `https://mcp.sysregister.com/mcp` | Planned per ADR 0016; implementation private |
| Vercel AI SDK middleware | Adapter | Candidate for a later release |
| LangChain, LangGraph, CrewAI | Adapter packages | Candidate for a later release |
| LiveKit voice agents | Adapter package | Candidate for a later release |
| OpenClaw plugin | Plugin package | Candidate for a later release |

Adapters wrap the official SDK and one front route per tool or call. No adapter carries an independent write path, and no adapter bypasses grants or rules. New adapters are separate versioned packages built against the published SDK.
