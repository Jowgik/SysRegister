# @sysregister/sdk

The TypeScript client for SysRegister, the enforced system of record.

```sh
npm install @sysregister/sdk
```

```ts
import { sreg } from "@sysregister/sdk";

const db = sreg({ url: "https://<label>.sysregister.dev", secretKey: process.env.SREG_SECRET_KEY! });
const outcome = await db.deploy(definitionsText, "sandbox");
const note = await db.kind("Note").start({ status: "draft" });
```

- Configuration, every call, the deploy's outcomes, the errors and the routes the client covers: https://docs.sysregister.com/pages/sdk-typescript.html
- The quickstart: https://docs.sysregister.com/pages/quickstart.html
- Every refusal code: https://docs.sysregister.com/pages/refusals.html
- What SysRegister does not offer yet: https://docs.sysregister.com/pages/work-in-progress.html
