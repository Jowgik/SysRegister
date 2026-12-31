// Every refusal is a typed error carrying its JG code (ADR 0005 section 5: "Refusals are the engine's codes, unchanged, with HTTP
// status by class"). The front answers a refusal as `{"code": ...}`, and an act the engine decided as answers.ts `ActAnswer`; nothing is
// thrown as a string, nothing is swallowed and no field an answer lacks is filled in.

import type { Suggestion } from "./answers.js";
import { everyCharacter, isDigit } from "./ascii.js";
import { Id } from "./id.js";
import { Fields, WireError } from "./json.js";

/** How the front refused: before the engine decided (its own refusal, or the trigger unit's), or after, as the engine recorded it. */
export type RefusalCase =
  | { readonly case: "front" }
  | { readonly case: "unproven" }
  | { readonly case: "refused"; readonly transaction: Id; readonly time: bigint }
  | { readonly case: "repeated"; readonly first: Id; readonly time: bigint };

/** What a refusal says and what to do next, as the unit that owns its code writes them: the words a developer reads (ADR 0005 section 5). */
export interface RefusalWords {
  readonly says: string;
  readonly next: string;
}

/**
 * The cause a refusal wraps, as the reply's `cause` shows it beside the code (crates/front/src/refusal.rs): a founding the engine refused or
 * could not prove, a writer that stopped on a refusal of its own, or rows that could not be read. A refusal that wraps none shows none.
 */
export type RefusalCause =
  | { readonly case: "none" }
  | { readonly case: "refused"; readonly code: string }
  | { readonly case: "unproven"; readonly code: string }
  | { readonly case: "writer_stopped"; readonly code: string; readonly cause: RefusalCause }
  | { readonly case: "rows_unreadable"; readonly codes: readonly string[] };

/** Where in the definitions file the front found a refusal: the line of the text and the field it names, or that the refusal is not of the file. */
export type DefinitionsPlace = { readonly case: "none" } | { readonly case: "at"; readonly line: number; readonly field: string };

/** The typed attempt history of a repeated refusal, as the front answers it: how many attempts the history holds (the first
 * refusal counted), the writer's time of the first refusal and of the latest attempt, and the agent that made the attempts. Each
 * field is null when a front of an older contract does not name it. */
export interface RefusalHistory {
  readonly count: number | null;
  readonly firstTime: bigint | null;
  readonly lastTime: bigint | null;
  readonly actor: Id | null;
}

/** The cause the reply's `cause` object shows. */
export function causeOf(fields: Fields): RefusalCause {
  const kind = fields.text("kind");
  switch (kind) {
    case "refused":
      return { case: "refused", code: checkedCode(fields.text("code"), fields.where) };
    case "unproven":
      return { case: "unproven", code: checkedCode(fields.text("code"), fields.where) };
    case "writer_stopped":
      return { case: "writer_stopped", code: checkedCode(fields.text("code"), fields.where), cause: fields.has("cause") ? causeOf(fields.object("cause")) : { case: "none" } };
    case "rows_unreadable":
      return { case: "rows_unreadable", codes: fields.list("rows").map((row) => checkedCode(row.text("code"), row.where)) };
    default:
      throw new WireError(fields.where, `cause ${JSON.stringify(kind)} is none the front names`);
  }
}

/** The front refused a request, with the engine's code and the HTTP status of the code's class. */
export class SregRefusal extends Error {
  constructor(
    readonly code: string,
    readonly status: number,
    readonly came: RefusalCase,
    readonly words: RefusalWords | null = null,
    override readonly cause: RefusalCause = { case: "none" },
    readonly place: DefinitionsPlace = { case: "none" },
    /** The units and nodes a refused act names, those that break the version a refused move goes to; null when the answer names none of them. */
    readonly units: readonly Id[] | null = null,
    /** What breaks each unit or node a refused act names, and the change that mends it; null when the answer names none of them. */
    readonly suggestions: readonly Suggestion[] | null = null,
    /** True when this is the first answer to the act's ask, false for a replay or a repeated outcome; null when the answer names no marker. */
    readonly first: boolean | null = null,
    /** The attempt history of a repeated refusal; null when the answer is not repeated or names none of its fields. */
    readonly history: RefusalHistory | null = null,
  ) {
    super(SregRefusal.words(code, status, came));
    this.name = "SregRefusal";
  }

  static words(code: string, status: number, came: RefusalCase): string {
    switch (came.case) {
      case "front":
        return `${code}: the front refused the request (HTTP ${status})`;
      case "unproven":
        return `${code}: the front could not prove the request's claim (HTTP ${status})`;
      case "refused":
        return `${code}: the engine refused the act and recorded it as transaction ${came.transaction} (HTTP ${status})`;
      case "repeated":
        return `${code}: the engine refused the act as a repeat of transaction ${came.first}, which it refused first (HTTP ${status})`;
    }
  }
}

/** The request reached no contract answer: the connection failed, or a gateway or non-JSON HTTP answer arrived instead. The HTTP status is null when no answer arrived at all. */
export class SregTransportError extends Error {
  constructor(readonly method: string, readonly target: string, readonly failure: Error, readonly status: number | null = null) {
    super(`${method} ${target} reached no answer${status === null ? "" : " (HTTP " + status + ")"}: ${failure.message}`);
    this.name = "SregTransportError";
  }
}

/** A code is `JG` and digits (crates/base/src/lib.rs `code_number`). */
export function checkedCode(code: string, where: string): string {
  const digits = code.slice(2);
  if (!code.startsWith("JG") || digits.length === 0 || !everyCharacter(digits, isDigit)) {
    throw new WireError(where, `${JSON.stringify(code)} is not a JG code`);
  }
  return code;
}
