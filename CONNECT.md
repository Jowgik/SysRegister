# Connect an application or agent to SysRegister

This guide installs the TypeScript SDK, the Python SDK or the local MCP server and makes a first signed request. All three clients talk to the same front server and use a product URL with a secret key.

## Before you start

You need:

- A product ID and secret key from [console.sysregister.com](https://console.sysregister.com).
- The hosted URL for that product, or a local engine deployment while developing.
- Node 22.22.0 and npm 10.9.4 for the TypeScript SDK and MCP package.
- Python 3.11 or newer for the Python SDK.

Published versions on 2026-12-24 are `@sysregister/sdk` 0.1.2, `@sysregister/mcp` 0.1.2 and `sysregister` 0.1.2.

Keep the secret key in the environment. Do not put it in a browser, mobile app, client bundle or commit.

## TypeScript SDK

```sh
npm install @sysregister/sdk
```

```ts
import { readFileSync } from "node:fs";
import { sreg } from "@sysregister/sdk";

const db = sreg({
  url: "https://<product-id>.sysregister.com",
  secretKey: process.env.SREG_SECRET_KEY!,
});

await db.deploy(readFileSync("definitions.json", "utf8"), "sandbox");
const note = await db.kind("Note").start({ status: "draft" });
console.log(note);
```

The client holds the key locally, signs each request as an Ed25519 claim and returns typed refusal errors. Full API coverage is documented at [docs.sysregister.com/pages/sdk-typescript.html](https://docs.sysregister.com/pages/sdk-typescript.html).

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

db.deploy(open("definitions.json", encoding="utf-8").read(), "sandbox")
note = db.kind("Note").start({"status": "draft"})
print(note)
```

See [docs.sysregister.com/pages/sdk-python.html](https://docs.sysregister.com/pages/sdk-python.html) for the Python calls and errors.

## Local MCP server

`@sysregister/mcp` runs a local MCP server over stdio and exposes SysRegister tools to an AI coding agent. It uses the TypeScript SDK and your developer key.

```sh
npm install -g @sysregister/mcp
sreg-mcp
```

A typical MCP client configuration:

```json
{
  "mcpServers": {
    "sysregister": {
      "command": "sreg-mcp",
      "env": {
        "SREG_URL": "https://<product-id>.sysregister.com",
        "SREG_SECRET_KEY": "sreg_secret_..."
      }
    }
  }
}
```

The server reads both settings once at start. Supported tools cover contract reading, definitions, deploys, acts, reads and refusals. See [docs/integrate/mcp.md](docs/integrate/mcp.md) for details.

## Hosted MCP

`https://mcp.sysregister.com/mcp` is the planned hosted streamable HTTP endpoint with OAuth 2.1 authorization, a server-held developer key, audit logging and rate limits. The hosted implementation stays private. Local stdio MCP is available now.

## Contract and routes

The contract snapshot in this repository is `spec/contract.json`. A live product serves its contract at `GET /v1/contract`. Every SDK call maps to a front route, and grants, rules and limits stay enforced inside the engine.

## Responses and refusals

An applied act returns its outcome and stored identifiers. A refused act returns a refusal code with transaction and agent context; it moves no state and is recorded as a refusal. Sensitive fact values are encrypted and omitted from logs.
