# Getting started with SysRegister

Date: written 2026-12-24, last changed 2026-12-24.
Summary: First product, definitions deploy, applied act and refused act through an SDK.
Why it exists: Short integration path for developers and AI agents.

1. Sign in at https://console.sysregister.com and create a product for the sandbox environment.
2. Copy the product URL and sandbox secret key into environment variables.
3. Install `@sysregister/sdk` or `sysregister`.
4. Declare kinds in JSON, deploy them with `deploy(definitions, "sandbox")`, then call an operation with `kind(...).start(...)`.
5. Read the applied outcome or the typed refusal code. Refused acts are stored as refusals and move no state.

See [CONNECT.md](../../CONNECT.md) for code samples and [controls.md](controls.md) for grants, rules and sensitive facts.
