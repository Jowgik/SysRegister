// The `Why` of a call that takes its reason and its idempotency key as two arguments (acts.ts, nodes.ts). Internal: index.ts does not export it.

import type { Why } from "./jowgik.js";

/** The `Why` of an act for `reason` under `idempotencyKey`, or under no key of the caller's when it is undefined. */
export function whyOf(reason: string, idempotencyKey: string | undefined): Why {
  return idempotencyKey === undefined ? { reason } : { reason, idempotencyKey };
}
