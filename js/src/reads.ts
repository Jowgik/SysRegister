// The answer of the signed read `POST /v1/walls/{wall}/reads` (ADR 0005 section 5; crates/serve/src/lib.rs `facts`): the contract shows no
// schema of it, so its type and its reader are written here. Every answer the contract shows a schema of is in answers.ts, made from it.

import { bytesOf, idOf, stanceIn } from "./answer_reads.js";
import { decodeValue, FactValue, Stance } from "./fact.js";
import { Id } from "./id.js";
import { Fields } from "./json.js";

/** A fact a unit holds, as a read shows it: its stance and the transaction that stated it. */
export interface HeldFact {
  readonly attribute: Id;
  readonly value: FactValue;
  readonly stance: Stance;
  readonly transaction: Id;
}

/** `POST /v1/walls/{wall}/reads`: the facts a unit holds now, each with its stance and the transaction that stated it; a retraction is a line of its own. */
export interface UnitFacts {
  readonly unit: Id;
  readonly facts: readonly HeldFact[];
}

/** The signed read's answer (crates/serve/src/lib.rs `facts`): each fact's value decoded by its `type`. */
export function unitFactsOf(fields: Fields): UnitFacts {
  return {
    unit: idOf(fields, "unit"),
    facts: fields.list("facts").map((each) => ({
      attribute: idOf(each, "attribute"),
      value: decodeValue(each.number("type"), bytesOf(each, "value")),
      stance: stanceIn(each, "stance"),
      transaction: idOf(each, "transaction"),
    })),
  };
}
