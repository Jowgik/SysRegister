# MCP integration

Date: written 2026-12-24, last changed: 2026-12-24.
Summary: Local stdio MCP setup and hosted streamable HTTP MCP design.
Why it exists: One MCP guide for the public repository.

## Local stdio server

Package: `@sysregister/mcp` 0.1.1. Entry point: `sreg-mcp`. Transport: stdio. Configuration: product URL and secret key through environment variables. The server depends on `@sysregister/sdk` 0.1.1 and uses the same front routes as the SDK.

## Hosted streamable HTTP server

Endpoint: `https://mcp.sysregister.com/mcp`. Per ADR 0016, the hosted MCP exposes the same tool names and inputs as the local server. Authentication uses OAuth 2.1 authorization in the console, a short-lived organization-scoped token, and a server-side developer key that never reaches the agent. Tool calls are logged in Audit with tool, time and outcome, without fact values.

Both servers share one typed tool registry. The hosted implementation remains private and is not shipped in this repository.

## Tool contract rules

Every tool maps to one front request. The MCP layer returns front refusals unchanged, performs no rule checks of its own, holds no state across calls, and never bypasses grant checks.
