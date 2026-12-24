# MCP integration

SysRegister ships a local MCP server for AI coding agents and plans a hosted streamable HTTP server with the same tool surface.

## Local stdio server

The local server is published as `@sysregister/mcp` 0.1.2 and depends on `@sysregister/sdk` 0.1.2. It runs over standard input and output, so it works with desktop and terminal MCP clients.

```sh
npm install -g @sysregister/mcp
```

Set `SREG_URL` to the product URL and `SREG_SECRET_KEY` to a secret key. The server reads both once at start and never logs key text.

Example client configuration:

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

The tools cover listing kinds, validating and deploying definitions, starting and changing units, listing and reading units, and explaining refusals. Every tool maps to a front request and returns front refusals unchanged.

## Hosted streamable HTTP server

The hosted endpoint at `https://mcp.sysregister.com/mcp` is planned to expose the same tool names and inputs as the local server. Authentication will use OAuth 2.1 in the console with a short-lived organization-scoped token and a server-side developer key that never reaches the agent. Tool calls will be logged in Audit with tool, time and outcome, without fact values.

The hosted implementation stays private and is not shipped in this repository.

## Tool contract rules

The MCP layer does not perform rule checks on its own. It holds no state across calls, does not bypass grant checks and returns refusal codes with their status and words unchanged. That keeps the engine as the one owner of validation and history.
