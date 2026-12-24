# Framework and language integrations

SysRegister provides official SDKs and a local MCP server. This page lists what is supported today and what is planned.

| Integration | Package | Status |
| --- | --- | --- |
| TypeScript SDK | `@sysregister/sdk` 0.1.2 | Supported; published on npm |
| Python SDK | `sysregister` 0.1.2 | Supported; published on PyPI |
| Local MCP server | `@sysregister/mcp` 0.1.2 | Supported over stdio; published on npm |
| REST HTTP API | Contract routes | Supported through the SDKs and direct signed HTTP |
| Hosted MCP over streamable HTTP | `https://mcp.sysregister.com/mcp` | Planned per ADR 0016; implementation private |
| Vercel AI SDK middleware | Adapter | Candidate for a later release |
| LangChain, LangGraph, CrewAI | Adapter packages | Candidate for a later release |
| LiveKit voice agents | Adapter package | Candidate for a later release |
| OpenClaw plugin | Plugin package | Candidate for a later release |

Adapters wrap the official SDK and one front route per tool or call. They do not carry an independent write path and do not bypass grants or rules. New adapters are separate versioned packages built against the published SDK.

For setup details, start with the [getting started guide](getting-started.md) or [MCP integration](mcp.md).
