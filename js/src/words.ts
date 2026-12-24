// The closed sets of words more than one module reads or numbers, each once: the operation each grant word names, and the environment a
// developer names. The definitions file's own words are definition_words.ts, made from the engine's types. Internal: index.ts does not
// export it; a module that publishes a set names it from here.

import type { BodyGrant } from "./body.js";
import { Operation } from "./command.js";
import type { Target } from "./developer.js";
import { WireError } from "./json.js";

/**
 * How a fact is held unique, as the file writes it. Written here by hand: the engine closes these words by a match on text
 * (crates/unit/src/unique/comparison.rs `Comparison::named`), so no type of the file lists them.
 */
export const COMPARISON_WORDS = ["exact", "ignoring_case"] as const;

export type ComparisonWord = (typeof COMPARISON_WORDS)[number];

/** The version of the Agent kind a founding carries, which every agent started after it is under. */
export const AGENT_KIND_VERSION = 1n;

/** The operation each grant word names (crates/engine/src/body.rs). */
export function operationGranted(grant: BodyGrant): Operation {
  switch (grant) {
    case "start":
      return Operation.Start;
    case "state":
      return Operation.State;
    case "retract":
      return Operation.Retract;
    case "join":
      return Operation.Join;
    case "leave":
      return Operation.Leave;
    case "move":
      return Operation.Transfer;
    case "declare":
      return Operation.Declare;
    case "end":
      return Operation.End;
    case "found":
      return Operation.Create;
    case "begin_key":
      return Operation.BeginKey;
    case "end_key":
      return Operation.EndKey;
  }
}

/** The environment an answer names, or that it names neither. */
export function targetOf(text: string, where: string): Target {
  if (text === "sandbox" || text === "production") {
    return text;
  }
  throw new WireError(where, `environment ${JSON.stringify(text)} is neither sandbox nor production`);
}
