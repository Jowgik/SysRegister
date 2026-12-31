// Made by crates/contract/src/sdk_scope.rs from the engine's one layout of a clause (`Clause::parts`): never edited by hand.
// Written again by the program sdk-codes (crates/contract/src/bin/sdk_codes.rs), run at the repository's root.

import { Put } from "./bytes.js";
import type { Id } from "./id.js";
import { putRule } from "./rules.js";
import type { Rule } from "./rules.js";

/** One limit of a grant, named by the word the grants route shows it by. An act that goes beyond it is refused. */
export type Clause =
  /** Every unit the act touches is of the kind named. */
  | { readonly clause: "kind"; readonly kind: string }
  /** Every fact the act states is one of these attributes; a read opens these and no other. */
  | { readonly clause: "fields"; readonly fields: readonly Id[] }
  /** The rule holds of every unit the act starts or changes, as the act leaves it. */
  | { readonly clause: "holds"; readonly rule: Rule }
  /** The act moves at most this amount of the measure, in minor units, over all its transfers. */
  | { readonly clause: "moves"; readonly measure: Id; readonly atMost: bigint };

/** What a grant's holder may do with it: all its operation does, or only what every clause admits. A limited scope holds at least one clause. */
export type Scope =
  | { readonly case: "open" }
  | { readonly case: "limited"; readonly first: Clause; readonly rest: readonly Clause[] };

/** The scope that limits nothing. */
export const openScope: Scope = { case: "open" };

/** The scope within every clause given: at least one. */
export function within(first: Clause, ...rest: readonly Clause[]): Scope {
  return { case: "limited", first, rest };
}

/** The ids as the engine holds a set of them: each once, in order. */
function putIds(put: Put, ids: readonly Id[]): void {
  const held = [...new Set(ids)].sort();
  put.count(held.length);
  for (const id of held) {
    put.id(id);
  }
}

function putClause(put: Put, clause: Clause): void {
  switch (clause.clause) {
    case "kind":
      put.number(1n);
      put.text(clause.kind);
      break;
    case "fields":
      put.number(2n);
      putIds(put, clause.fields);
      break;
    case "holds":
      put.number(3n);
      putRule(put, clause.rule);
      break;
    case "moves":
      put.number(4n);
      put.id(clause.measure);
      put.number(clause.atMost);
      break;
  }
}

/** The scope's bytes, as a signed command holds them (`Clauses::encode`): the count of its clauses, then each clause's number and parts. */
export function scopeBytes(scope: Scope): Uint8Array {
  const clauses = scope.case === "open" ? [] : [scope.first, ...scope.rest];
  const put = new Put().count(clauses.length);
  for (const clause of clauses) {
    putClause(put, clause);
  }
  return put.done();
}
