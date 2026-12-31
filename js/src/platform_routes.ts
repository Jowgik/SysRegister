// The query of the platform's operations read (docs/contract.json; crates/serve/src/operations/asked.rs). The `Front` signs and sends it;
// the path is routes.ts's and the answer answers.ts's.

import { filterQuery } from "./ops.js";

/** The query of `GET /v1/platform/operations`: the window's first and last second, each the front's UTC second
 * `YYYY-MM-DDTHH:MM:SSZ`, how many environments the page holds (1 to 100, the front's 20 when left out) and the `next` the page before
 * gave. The front refuses another form with its own code. */
export interface OperationsWindow {
  readonly from: string;
  readonly to: string;
  readonly limit?: number;
  readonly after?: string;
}

/** The names of the window's query pairs, as the contract names them, in the order the SDK writes them. */
export const OPERATIONS_FILTERS = ["from", "to", "limit", "after"] as const satisfies readonly (keyof OperationsWindow)[];

/** The query text of `window`, in the order of `OPERATIONS_FILTERS`. */
export function operationsQuery(window: OperationsWindow): string | null {
  return filterQuery(OPERATIONS_FILTERS, window);
}
