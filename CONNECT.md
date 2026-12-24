# Connect an application or agent to SysRegister

Date: written 2026-12-24, last changed 2026-12-24.
Summary: Install the TypeScript SDK, Python SDK or local MCP server and make the first signed request.
Why it exists: One connection guide adapted from common agent-database onboarding patterns.

## Prerequisites

- A SysRegister product ID and secret key from https://console.sysregister.com
- A hosted product URL, or a local engine deployment for development
- Node 22.22.0 and npm 10.9.4 for TypeScript and MCP
- Python 3.11 or later for the Python SDK
- Published package versions: `@sysregister/sdk` 0.1.2, `@sysregister/mcp` 0.1.2 and `sysregister` 0.1.2

## TypeScript SDK

```sh
npm install @sysregister/sdk
```

```ts
import { sreg } from "@sysregister/sdk";

const db = sreg({
  url: "https://<product-id>.sysregister.com",
  secretKey: process.env.SREG_SECRET_KEY!,
});

await db.kind("Note").start({ status: "draft" });
```

The SDK creates keys locally, signs each request as an Ed25519 claim and returns typed refusal errors.

## Python SDK

```sh
python -m pip install sysregister
```

```python
import os
import sysregister

db = sysregister.sreg(
    url="https://<product-id>.sysregister.com",
    secret_key=os.environ["SREG_SECRET_KEY"],
)

db.kind("Note").start({"status": "draft"})
```

## Local MCP server

The local MCP package runs over stdio and exposes the same tool names and inputs as the future hosted MCP endpoint. It uses the TypeScript SDK and the developer's key.

```sh
npm install -g @sysregister/mcp
sreg-mcp
```

Configure your MCP client to run `sreg-mcp` with the product URL and secret key in the environment. Supported tools cover contract reading, definitions, deploys, acts, reads and refusals.

## Hosted MCP

`https://mcp.sysregister.com/mcp` is the planned streamable HTTP MCP endpoint with OAuth 2.1 authorization, server-held developer key, audit logging and rate limits. Hosted implementation stays private; local stdio is available now.

## Contract and routes

The wire contract in this repository is `spec/contract.json`. The live product contract is `GET /v1/contract`. Every SDK call maps to a front route and keeps grant and rule checks in the engine.

## Response conventions

An applied act returns its outcome and stored ids. A refused act returns a refusal code with a transaction and agent context; the act moves nothing and is recorded as a refusal. Sensitive facts are encrypted and omitted from logs.
