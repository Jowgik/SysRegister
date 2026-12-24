# Getting started with SysRegister

This short guide takes you from an empty console account to one applied write and one refused write using an SDK.

## 1. Create a product and key

Sign in at [console.sysregister.com](https://console.sysregister.com), create a product for the sandbox environment, and copy its URL and sandbox secret key. Store the key in an environment variable such as `SREG_SECRET_KEY`; the SDK reads it from the process environment.

## 2. Install a client

```sh
npm install @sysregister/sdk
# or
pip install sysregister
```

The current published versions are 0.1.2 for both SDKs and for `@sysregister/mcp`. See [CONNECT.md](../../CONNECT.md) for examples in both languages.

## 3. Declare and deploy kinds

A definitions file describes the kinds your application uses. Deploying sends a signed command to the front, which checks the declarations and stores them in the wall's record.

```ts
await db.deploy(definitionsText, "sandbox");
```

## 4. Start a unit and read it back

```ts
const started = await db.kind("Note").start({ status: "draft" });
const note = await db.kind("Note").read(started.unit);
```

Python uses the same shape with dictionaries:

```python
started = db.kind("Note").start({"status": "draft"})
note = db.kind("Note").read(started.id)
```

## 5. See a refusal

Send a state the kind does not allow, for example starting a note with a status that is not its first state. The front refuses the act with a typed code, records the refusal transaction and leaves the record unchanged.

Refusals are ordinary results you can inspect and display. The refusal page at [docs.sysregister.com/pages/refusals.html](https://docs.sysregister.com/pages/refusals.html) explains each code.

## Next steps

- [Controls and rules](controls.md): grants, declarations, rules and privacy.
- [Frameworks](frameworks.md): supported SDKs, MCP and planned adapters.
- [MCP](mcp.md): connect an AI coding agent to a product.
