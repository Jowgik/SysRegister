// The query of a wall's acts list (contract 16; crates/serve/src/ops.rs). The answers of the wall's operations routes, the acts list among
// them, are in answers.ts, made from the contract.

import { Id } from "./id.js";

/** The filters of `GET /v1/walls/{wall}/acts` (crates/serve/src/ops.rs `parse_query`): each one set narrows the list. A time is the
 * front's UTC second, `YYYY-MM-DDTHH:MM:SSZ`; the front refuses another form with its own code. */
export interface ActsFilter {
  readonly agent?: Id;
  readonly code?: string;
  readonly from?: string;
  readonly to?: string;
}

/** The names of the acts list's filters, as the front's query names them (crates/serve/src/route.rs `AGENT_FILTER` to `TO_FILTER`), in
 * the order the SDK writes them. */
export const ACTS_FILTERS = ["agent", "code", "from", "to"] as const satisfies readonly (keyof ActsFilter)[];

/** The query text of `filter`, each set filter as `name=value` with its value percent-encoded, in the order of `names`; null when no
 * filter is set, so the target carries no `?`. */
export function filterQuery<Name extends string>(names: readonly Name[], filter: { readonly [name in Name]?: string | number }): string | null {
  const pairs: string[] = [];
  for (const name of names) {
    const value = filter[name];
    if (value !== undefined) {
      pairs.push(`${name}=${encodeURIComponent(value)}`);
    }
  }
  return pairs.length === 0 ? null : pairs.join("&");
}

/** The query text of an acts list's `filter`, in the order of `ACTS_FILTERS`. */
export function actsQuery(filter: ActsFilter): string | null {
  return filterQuery(ACTS_FILTERS, filter);
}
