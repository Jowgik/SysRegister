// Made by sdk/python/scripts/routes.py from docs/contract.json, the front's own answer to `GET /v1/contract`: never edited by hand.
// Written again by: python3 sdk/python/scripts/routes.py typescript-answers > sdk/typescript/src/answers.ts
// Every answer the contract shows a schema of: its type and its reader. A field that is absent, of another type or malformed is a
// `WireError` naming it; a field the contract says is left out or null is null.

import { bytesOf, codeOf, cursorOf, factOf, idOf, idsOf, secretOf, shownOnceOf, siblingsOf, sizedOf, stanceIn, wordOf } from "./answer_reads.js";
import type { Target } from "./bodies.js";
import type { FactValue, Stance } from "./fact.js";
import type { Id } from "./id.js";
import type { Fields, Json } from "./json.js";
import type { SecretKey, ShownOnce } from "./secretkey.js";
import { HASH_BYTES, KEY_BYTES, SIGNATURE_BYTES } from "./sizes.js";

/** One of `suggestions` of `CreationAnswer`. */
export interface Suggestion {
  readonly unit: Id;
  /** what of the unit or node breaks the version moved to, and the change that brings it to that version; a sensitive value is never in it */
  readonly says: string;
}

export function suggestionOf(fields: Fields): Suggestion {
  return {
    unit: idOf(fields, "unit"),
    says: fields.text("says"),
  };
}

/** The answer of `POST /v1/walls/{wall}/founding`. */
export interface CreationAnswer {
  /** applied, refused, repeated or unproven */
  readonly outcome: "applied" | "refused" | "repeated" | "unproven";
  /** the name of the wall's first key */
  readonly key: string;
  /** the act's transaction, or the first refusal's when the act repeats it; left out for an unproven act, which records none */
  readonly transaction: Id | null;
  /** microseconds, the time of the act; left out for an unproven act */
  readonly time: bigint | null;
  /** the refusal's code; null for an applied act; null from a front of an older contract, which does not name it */
  readonly code: string | null;
  /** true when this is the first answer to its ask, false for a replay or a repeated outcome (never left out as false); left out for an unproven act, which records no outcome */
  readonly first: boolean | null;
  /** a unit an applied act started, in the order the command named them; null from a front of an older contract, which does not name it */
  readonly started: readonly Id[] | null;
  /** how many attempts the repeated refusal has had, the first refusal counted; left out for an applied act, a first refusal and an unproven act */
  readonly count: number | null;
  /** microseconds, the writer's time of the first refusal of the history; left out for an applied act, a first refusal and an unproven act */
  readonly firstTime: bigint | null;
  /** microseconds, the writer's time of the latest attempt of the history; left out for an applied act, a first refusal and an unproven act */
  readonly lastTime: bigint | null;
  /** the agent that made the repeated refusal's attempts; left out for an applied act, a first refusal and an unproven act */
  readonly actor: Id | null;
  /** the refusal's next step; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it */
  readonly next: string | null;
  /** what the refusal says; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it */
  readonly says: string | null;
  /** null from a front of an older contract, which does not name it */
  readonly suggestions: readonly Suggestion[] | null;
  /** a unit an applied act made a version of, or a unit or node that breaks the version a refused move goes to; null from a front of an older contract, which does not name it */
  readonly units: readonly Id[] | null;
}

export function creationAnswerOf(fields: Fields): CreationAnswer {
  return {
    outcome: wordOf(fields, "outcome", ["applied", "refused", "repeated", "unproven"] as const),
    key: fields.text("key"),
    transaction: fields.has("transaction") ? idOf(fields, "transaction") : null,
    time: fields.has("time") ? fields.whole("time") : null,
    code: !fields.has("code") || fields.isNull("code") ? null : codeOf(fields, "code"),
    first: fields.has("first") ? fields.boolean("first") : null,
    started: fields.has("started") ? idsOf(fields, "started") : null,
    count: fields.has("count") ? fields.number("count") : null,
    firstTime: fields.has("firstTime") ? fields.whole("firstTime") : null,
    lastTime: fields.has("lastTime") ? fields.whole("lastTime") : null,
    actor: fields.has("actor") ? idOf(fields, "actor") : null,
    next: !fields.has("next") || fields.isNull("next") ? null : fields.text("next"),
    says: !fields.has("says") || fields.isNull("says") ? null : fields.text("says"),
    suggestions: fields.has("suggestions") ? fields.list("suggestions").map((each) => suggestionOf(each)) : null,
    units: fields.has("units") ? idsOf(fields, "units") : null,
  };
}

/** The answer of `POST /v1/products/{product}/walls/{wall}/acts`. */
export type ActAnswer =
  | {
      readonly case: "applied";
      /** the act's transaction, or the first refusal's when the act repeats it; left out for an unproven act, which records none */
      readonly transaction: Id;
      /** microseconds, the time of the act; left out for an unproven act */
      readonly time: bigint;
      /** a unit an applied act made a version of, or a unit or node that breaks the version a refused move goes to; null from a front of an older contract, which does not name it */
      readonly units: readonly Id[] | null;
      /** a unit an applied act started, in the order the command named them; null from a front of an older contract, which does not name it */
      readonly started: readonly Id[] | null;
      /** true when this is the first answer to its ask, false for a replay or a repeated outcome (never left out as false); left out for an unproven act, which records no outcome */
      readonly first: boolean | null;
    }
  | {
      readonly case: "refused";
      /** the refusal's code; null for an applied act */
      readonly code: string;
      /** the act's transaction, or the first refusal's when the act repeats it; left out for an unproven act, which records none */
      readonly transaction: Id;
      /** microseconds, the time of the act; left out for an unproven act */
      readonly time: bigint;
      /** what the refusal says; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it */
      readonly says: string | null;
      /** the refusal's next step; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it */
      readonly next: string | null;
      /** a unit an applied act made a version of, or a unit or node that breaks the version a refused move goes to; null from a front of an older contract, which does not name it */
      readonly units: readonly Id[] | null;
      /** null from a front of an older contract, which does not name it */
      readonly suggestions: readonly Suggestion[] | null;
      /** true when this is the first answer to its ask, false for a replay or a repeated outcome (never left out as false); left out for an unproven act, which records no outcome */
      readonly first: boolean | null;
    }
  | {
      readonly case: "repeated";
      /** the refusal's code; null for an applied act */
      readonly code: string;
      /** the act's transaction, or the first refusal's when the act repeats it; left out for an unproven act, which records none */
      readonly transaction: Id;
      /** microseconds, the time of the act; left out for an unproven act */
      readonly time: bigint;
      /** what the refusal says; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it */
      readonly says: string | null;
      /** the refusal's next step; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it */
      readonly next: string | null;
      /** a unit an applied act made a version of, or a unit or node that breaks the version a refused move goes to; null from a front of an older contract, which does not name it */
      readonly units: readonly Id[] | null;
      /** null from a front of an older contract, which does not name it */
      readonly suggestions: readonly Suggestion[] | null;
      /** true when this is the first answer to its ask, false for a replay or a repeated outcome (never left out as false); left out for an unproven act, which records no outcome */
      readonly first: boolean | null;
      /** how many attempts the repeated refusal has had, the first refusal counted; left out for an applied act, a first refusal and an unproven act */
      readonly count: number | null;
      /** microseconds, the writer's time of the first refusal of the history; left out for an applied act, a first refusal and an unproven act */
      readonly firstTime: bigint | null;
      /** microseconds, the writer's time of the latest attempt of the history; left out for an applied act, a first refusal and an unproven act */
      readonly lastTime: bigint | null;
      /** the agent that made the repeated refusal's attempts; left out for an applied act, a first refusal and an unproven act */
      readonly actor: Id | null;
    }
  | {
      readonly case: "unproven";
      /** the refusal's code; null for an applied act */
      readonly code: string;
      /** what the refusal says; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it */
      readonly says: string | null;
      /** the refusal's next step; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it */
      readonly next: string | null;
    };

export function actAnswerOf(fields: Fields): ActAnswer {
  switch (wordOf(fields, "outcome", ["applied", "refused", "repeated", "unproven"])) {
    case "applied":
      return {
        case: "applied",
        transaction: idOf(fields, "transaction"),
        time: fields.whole("time"),
        units: fields.has("units") ? idsOf(fields, "units") : null,
        started: fields.has("started") ? idsOf(fields, "started") : null,
        first: fields.has("first") ? fields.boolean("first") : null,
      };
    case "refused":
      return {
        case: "refused",
        code: codeOf(fields, "code"),
        transaction: idOf(fields, "transaction"),
        time: fields.whole("time"),
        says: !fields.has("says") || fields.isNull("says") ? null : fields.text("says"),
        next: !fields.has("next") || fields.isNull("next") ? null : fields.text("next"),
        units: fields.has("units") ? idsOf(fields, "units") : null,
        suggestions: fields.has("suggestions") ? fields.list("suggestions").map((each) => suggestionOf(each)) : null,
        first: fields.has("first") ? fields.boolean("first") : null,
      };
    case "repeated":
      return {
        case: "repeated",
        code: codeOf(fields, "code"),
        transaction: idOf(fields, "transaction"),
        time: fields.whole("time"),
        says: !fields.has("says") || fields.isNull("says") ? null : fields.text("says"),
        next: !fields.has("next") || fields.isNull("next") ? null : fields.text("next"),
        units: fields.has("units") ? idsOf(fields, "units") : null,
        suggestions: fields.has("suggestions") ? fields.list("suggestions").map((each) => suggestionOf(each)) : null,
        first: fields.has("first") ? fields.boolean("first") : null,
        count: fields.has("count") ? fields.number("count") : null,
        firstTime: fields.has("firstTime") ? fields.whole("firstTime") : null,
        lastTime: fields.has("lastTime") ? fields.whole("lastTime") : null,
        actor: fields.has("actor") ? idOf(fields, "actor") : null,
      };
    case "unproven":
      return {
        case: "unproven",
        code: codeOf(fields, "code"),
        says: !fields.has("says") || fields.isNull("says") ? null : fields.text("says"),
        next: !fields.has("next") || fields.isNull("next") ? null : fields.text("next"),
      };
  }
}

/** One of `entries` of `SealedBlock`. */
export interface BlockEntry {
  /** the table's name */
  readonly table: string;
  /** how many leaves the commit wrote in the table */
  readonly count: number;
  /** the root of those leaves, 32 bytes */
  readonly root: Uint8Array;
}

export function blockEntryOf(fields: Fields): BlockEntry {
  return {
    table: fields.text("table"),
    count: fields.number("count"),
    root: sizedOf(fields, "root", HASH_BYTES),
  };
}

/** The `block` of `TransactionOutcome`. */
export interface SealedBlock {
  readonly organization: Id;
  /** the commit's number in the wall, from 1 */
  readonly sequence: number;
  /** the head of the block before, 32 bytes; left out for the wall's first block */
  readonly previous: Uint8Array | null;
  /** the wall's root after the commit, 32 bytes */
  readonly organizationRoot: Uint8Array;
  readonly entries: readonly BlockEntry[];
  /** the block's head, 32 bytes */
  readonly head: Uint8Array;
}

export function sealedBlockOf(fields: Fields): SealedBlock {
  return {
    organization: idOf(fields, "wall"),
    sequence: fields.number("sequence"),
    previous: fields.has("previous") ? sizedOf(fields, "previous", HASH_BYTES) : null,
    organizationRoot: sizedOf(fields, "wall_root", HASH_BYTES),
    entries: fields.list("entries").map((each) => blockEntryOf(each)),
    head: sizedOf(fields, "head", HASH_BYTES),
  };
}

/** One of `arguments` of `ActCall`. */
export interface CallArgument {
  /** the parameter's name */
  readonly name: string;
  /** true when the value is shown, false when it is personal data, or the wall holds no version in force that says it is not */
  readonly shown: boolean;
  /** the value as the unit encodes it, base64; null when it is not shown */
  readonly value: string | null;
  /** the number of the value's type; null when the value is not shown */
  readonly valueType: number | null;
}

export function callArgumentOf(fields: Fields): CallArgument {
  return {
    name: fields.text("name"),
    shown: fields.boolean("shown"),
    value: fields.isNull("value") ? null : fields.text("value"),
    valueType: fields.isNull("valueType") ? null : fields.number("valueType"),
  };
}

/** One of `units` of `ActCall`. */
export interface CallUnit {
  /** the unit parameter's name */
  readonly name: string;
  readonly unit: Id;
}

export function callUnitOf(fields: Fields): CallUnit {
  return {
    name: fields.text("name"),
    unit: idOf(fields, "unit"),
  };
}

/** The `call` of `TransactionOutcome`. */
export interface ActCall {
  readonly arguments: readonly CallArgument[];
  /** kind (an operation kind was called), generic (the act names unit primitives), unkept (no command is stored with the act) or unread (the stored command does not read back under the kinds the wall holds now) */
  readonly case: string;
  /** the refusal's code; null unless the case is unread */
  readonly code: string | null;
  /** the operation kind's name; null unless the case is kind */
  readonly name: string | null;
  readonly units: readonly CallUnit[];
  /** the version called; null unless the case is kind */
  readonly version: number | null;
}

export function actCallOf(fields: Fields): ActCall {
  return {
    arguments: fields.list("arguments").map((each) => callArgumentOf(each)),
    case: fields.text("case"),
    code: fields.isNull("code") ? null : fields.text("code"),
    name: fields.isNull("name") ? null : fields.text("name"),
    units: fields.list("units").map((each) => callUnitOf(each)),
    version: fields.isNull("version") ? null : fields.number("version"),
  };
}

/** The `proof` of `ChangedVersion`. */
export interface LeafProof {
  /** the leaf's place among the table's leaves of the commit, from 0 */
  readonly index: number;
  /** how many leaves the proof's tree holds */
  readonly size: number;
  /** a sibling hash of the path, bottom up, 32 bytes */
  readonly path: readonly Uint8Array[];
}

export function leafProofOf(fields: Fields): LeafProof {
  return {
    index: fields.number("index"),
    size: fields.number("size"),
    path: siblingsOf(fields, "path", HASH_BYTES),
  };
}

/** One of `changed` of `TransactionOutcome`. */
export interface ChangedVersion {
  /** the version's leaf, 32 bytes */
  readonly leaf: Uint8Array;
  readonly proof: LeafProof;
  readonly unit: Id;
  /** the version's number, from 1 */
  readonly version: number;
}

export function changedVersionOf(fields: Fields): ChangedVersion {
  return {
    leaf: sizedOf(fields, "leaf", HASH_BYTES),
    proof: leafProofOf(fields.object("proof")),
    unit: idOf(fields, "unit"),
    version: fields.number("version"),
  };
}

/** One of `facts` of `TransactionOutcome`. */
export interface OutcomeFact {
  readonly attribute: Id;
  /** the fact's line in its transaction, from 1 */
  readonly line: number;
  /** the stance's number: asserted or taken back */
  readonly stance: Stance;
  readonly unit: Id;
  /** the value as the unit encodes it; a sensitive value is the sealed bytes its row holds, which the unit's versions open for the wall's own key */
  readonly value: Uint8Array;
  /** the number of the value's type */
  readonly valueType: number;
}

export function outcomeFactOf(fields: Fields): OutcomeFact {
  return {
    attribute: idOf(fields, "attribute"),
    line: fields.number("line"),
    stance: stanceIn(fields, "stance"),
    unit: idOf(fields, "unit"),
    value: bytesOf(fields, "value"),
    valueType: fields.number("valueType"),
  };
}

/** The `rule` of `GrantClause`. */
export interface KindRule {
  /** the left operand, as words: whose fact or what is read */
  readonly left: string;
  /** the operator: equal, not_equal, less_than, less_than_or_equal, greater_than, greater_than_or_equal, between, overlaps, disjoint, contains, adjacent or implies */
  readonly operator: string;
  /** the right operand, as words */
  readonly right: string;
  /** true when the rule reads the time of the act, so it is a time guard */
  readonly readsTime: boolean;
  /** the rule in the definitions file's form {left, operator, right}, with fact names where the wall states them and measure ids for holding */
  readonly form: Json;
}

export function kindRuleOf(fields: Fields): KindRule {
  return {
    left: fields.text("left"),
    operator: fields.text("operator"),
    right: fields.text("right"),
    readsTime: fields.boolean("reads_time"),
    form: fields.object("form").toJson(),
  };
}

/** One of `scope` of `HeldGrant`. */
export interface GrantClause {
  /** the most the act moves, in minor units; null unless the clause is moves */
  readonly atMost: bigint | null;
  /** kind (every unit the act touches is of the kind), fields (a write states no other fact, a read opens no other), holds (the rule holds for every unit the act starts or changes) or moves (the act moves at most an amount of a measure) */
  readonly clause: string;
  /** a fact's attribute, whose name GET /v1/walls/{wall}/kinds shows; none unless the clause is fields */
  readonly fields: readonly Id[];
  /** the kind's name; null unless the clause is kind */
  readonly kind: string | null;
  /** the measure's id; null unless the clause is moves */
  readonly measure: string | null;
  readonly rule: KindRule | null;
}

export function grantClauseOf(fields: Fields): GrantClause {
  return {
    atMost: fields.isNull("atMost") ? null : fields.whole("atMost"),
    clause: fields.text("clause"),
    fields: idsOf(fields, "fields"),
    kind: fields.isNull("kind") ? null : fields.text("kind"),
    measure: fields.isNull("measure") ? null : fields.text("measure"),
    rule: fields.has("rule") ? kindRuleOf(fields.object("rule")) : null,
  };
}

/** The `grant` of `TransactionOutcome`. */
export interface HeldGrant {
  readonly grant: Id;
  /** true when the scope has no clause and limits nothing, false when every clause listed must hold */
  readonly open: boolean;
  /** the operation the grant grants, such as start, state, join, move or read */
  readonly operation: string;
  readonly scope: readonly GrantClause[];
}

export function heldGrantOf(fields: Fields): HeldGrant {
  return {
    grant: idOf(fields, "grant"),
    open: fields.boolean("open"),
    operation: fields.text("operation"),
    scope: fields.list("scope").map((each) => grantClauseOf(each)),
  };
}

/** One of `memberships` of `TransactionOutcome`. */
export interface OutcomeMembership {
  /** how many members the node had after the row */
  readonly countAfter: number;
  /** true when the act joined the member, false when it took it out */
  readonly joined: boolean;
  readonly member: Id;
  readonly node: Id;
}

export function outcomeMembershipOf(fields: Fields): OutcomeMembership {
  return {
    countAfter: fields.number("countAfter"),
    joined: fields.boolean("joined"),
    member: idOf(fields, "member"),
    node: idOf(fields, "node"),
  };
}

/** One of `moved` of `TransactionOutcome`. */
export interface OutcomeMove {
  /** the line's amount in minor units: above zero when the holding rose, below when it fell */
  readonly amount: bigint;
  /** the holding's balance after the line, in minor units */
  readonly balance: bigint;
  readonly measure: Id;
  readonly unit: Id;
}

export function outcomeMoveOf(fields: Fields): OutcomeMove {
  return {
    amount: fields.whole("amount"),
    balance: fields.whole("balance"),
    measure: idOf(fields, "measure"),
    unit: idOf(fields, "unit"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/outcomes/{transaction}`. */
export interface TransactionOutcome {
  readonly transaction: Id;
  /** applied or refused */
  readonly outcome: "applied" | "refused";
  /** the refusal's code; null for an applied act */
  readonly code: string | null;
  /** the reason the act states */
  readonly reason: string;
  /** microseconds, the time of the act */
  readonly time: bigint;
  readonly trigger: Id;
  readonly agent: Id;
  readonly action: Id;
  readonly block: SealedBlock | null;
  readonly call: ActCall | null;
  readonly changed: readonly ChangedVersion[];
  readonly facts: readonly OutcomeFact[];
  readonly grant: HeldGrant | null;
  readonly grants: readonly HeldGrant[];
  /** the key whose proof signed the trigger; null for an act a kind caused */
  readonly key: Id | null;
  /** the signing key's actor name; null for a caused act or a key begun before keys carried metadata */
  readonly keyName: string | null;
  /** the name of the kind the transaction is realized under */
  readonly kind: string;
  /** the version of that kind the act ran under */
  readonly kindVersion: number;
  /** the transaction's leaf, 32 bytes */
  readonly leaf: Uint8Array;
  /** the level the act entered by; null when it wrote no act node */
  readonly level: string | null;
  readonly memberships: readonly OutcomeMembership[];
  readonly moved: readonly OutcomeMove[];
  /** true when the reader's read grant does not reach the whole wall: call and grants are left out, and changed, facts, memberships and moved hold only what the grant reaches */
  readonly narrowed: boolean;
  /** the refusal's next step; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it */
  readonly next: string | null;
  /** the operation the act called, such as start, state, join or move; null when its content was not one operation */
  readonly operation: string | null;
  /** every unit operation the act called, in ascending order; empty when it called none */
  readonly operations: readonly string[];
  /** the signing key's role; null for a caused act or a key begun before keys carried metadata */
  readonly role: string | null;
  /** what the refusal says; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it */
  readonly says: string | null;
  /** the signing key's actor tag; null for a caused act or a key begun before keys carried metadata */
  readonly tag: string | null;
}

export function transactionOutcomeOf(fields: Fields): TransactionOutcome {
  return {
    transaction: idOf(fields, "transaction"),
    outcome: wordOf(fields, "outcome", ["applied", "refused"] as const),
    code: fields.isNull("code") ? null : codeOf(fields, "code"),
    reason: fields.text("reason"),
    time: fields.whole("time"),
    trigger: idOf(fields, "trigger"),
    agent: idOf(fields, "agent"),
    action: idOf(fields, "action"),
    block: fields.has("block") ? sealedBlockOf(fields.object("block")) : null,
    call: fields.has("call") ? actCallOf(fields.object("call")) : null,
    changed: fields.list("changed").map((each) => changedVersionOf(each)),
    facts: fields.list("facts").map((each) => outcomeFactOf(each)),
    grant: fields.has("grant") ? heldGrantOf(fields.object("grant")) : null,
    grants: fields.list("grants").map((each) => heldGrantOf(each)),
    key: fields.has("key") ? idOf(fields, "key") : null,
    keyName: fields.isNull("key_name") ? null : fields.text("key_name"),
    kind: fields.text("kind"),
    kindVersion: fields.number("kindVersion"),
    leaf: sizedOf(fields, "leaf", HASH_BYTES),
    level: fields.isNull("level") ? null : fields.text("level"),
    memberships: fields.list("memberships").map((each) => outcomeMembershipOf(each)),
    moved: fields.list("moved").map((each) => outcomeMoveOf(each)),
    narrowed: fields.boolean("narrowed"),
    next: !fields.has("next") || fields.isNull("next") ? null : fields.text("next"),
    operation: fields.isNull("operation") ? null : fields.text("operation"),
    operations: fields.texts("operations"),
    role: fields.isNull("role") ? null : fields.text("role"),
    says: !fields.has("says") || fields.isNull("says") ? null : fields.text("says"),
    tag: fields.isNull("tag") ? null : fields.text("tag"),
  };
}

/** One of `applied` of `DeployAnswer`. */
export interface AppliedAct {
  readonly wall: Id;
  readonly transaction: Id;
  /** true when this is the first answer to the act's ask, false when the outcome replayed; null from a front of an older contract, which does not name it */
  readonly first: boolean | null;
}

export function appliedActOf(fields: Fields): AppliedAct {
  return {
    wall: idOf(fields, "wall"),
    transaction: idOf(fields, "transaction"),
    first: fields.has("first") ? fields.boolean("first") : null,
  };
}

/** One of `ending` of `KindEnds`. */
export interface KindEnd {
  /** the kind's name */
  readonly kind: string;
  /** deprecated until its end comes, retired from then on */
  readonly life: "deprecated" | "retired";
  /** microseconds, when the kind retires, or when it retired */
  readonly ends: bigint;
}

export function kindEndOf(fields: Fields): KindEnd {
  return {
    kind: fields.text("kind"),
    life: wordOf(fields, "life", ["deprecated", "retired"] as const),
    ends: fields.whole("ends"),
  };
}

/** The `kind_ends` of `DeployAnswer`. */
export interface KindEnds {
  readonly ending: readonly KindEnd[];
  /** a kind in force on the wall that the file does not hold: a deploy whose caller signs the step deprecates it */
  readonly leftOut: readonly string[];
}

export function kindEndsOf(fields: Fields): KindEnds {
  return {
    ending: fields.list("ending").map((each) => kindEndOf(each)),
    leftOut: fields.texts("left_out"),
  };
}

/** One of `next` of `DeployAnswer`. */
export type Step =
  | {
      readonly case: "declare_facts";
      readonly wall: Id;
      readonly project: Id;
      /** the reason the act is signed with */
      readonly reason: string;
      /** an attribute or a measure a declare_facts declares */
      readonly attributes: readonly Id[];
    }
  | {
      readonly case: "declare_kind";
      readonly wall: Id;
      readonly project: Id;
      /** the reason the act is signed with */
      readonly reason: string;
      /** the kind a declare_kind or a move carries, or a deprecate or a keep names */
      readonly kind: string;
      /** the version of the kind a declare_kind or a move carries */
      readonly version: bigint;
      /** the number of the kind's class */
      readonly class: bigint;
      /** the kind version's body as its class's codec writes it */
      readonly body: Uint8Array;
    }
  | {
      readonly case: "move";
      readonly wall: Id;
      readonly project: Id;
      /** the reason the act is signed with */
      readonly reason: string;
      /** the kind a declare_kind or a move carries, or a deprecate or a keep names */
      readonly kind: string;
      /** the version of the kind a declare_kind or a move carries */
      readonly version: bigint;
      /** the number of the kind's class */
      readonly class: bigint;
      /** the kind version's body as its class's codec writes it */
      readonly body: Uint8Array;
      /** the project's sealed declaring act of the version, which a move carries; empty for the other steps */
      readonly declaring: Uint8Array;
    }
  | {
      readonly case: "deprecate";
      readonly wall: Id;
      readonly project: Id;
      /** the reason the act is signed with */
      readonly reason: string;
      /** the kind a declare_kind or a move carries, or a deprecate or a keep names */
      readonly kind: string;
    }
  | {
      readonly case: "keep";
      readonly wall: Id;
      readonly project: Id;
      /** the reason the act is signed with */
      readonly reason: string;
      /** the kind a declare_kind or a move carries, or a deprecate or a keep names */
      readonly kind: string;
    };

export function stepOf(fields: Fields): Step {
  switch (wordOf(fields, "act", ["declare_facts", "declare_kind", "move", "deprecate", "keep"])) {
    case "declare_facts":
      return {
        case: "declare_facts",
        wall: idOf(fields, "wall"),
        project: idOf(fields, "project"),
        reason: fields.text("reason"),
        attributes: idsOf(fields, "attributes"),
      };
    case "declare_kind":
      return {
        case: "declare_kind",
        wall: idOf(fields, "wall"),
        project: idOf(fields, "project"),
        reason: fields.text("reason"),
        kind: fields.text("kind"),
        version: fields.whole("version"),
        class: fields.whole("class"),
        body: bytesOf(fields, "body"),
      };
    case "move":
      return {
        case: "move",
        wall: idOf(fields, "wall"),
        project: idOf(fields, "project"),
        reason: fields.text("reason"),
        kind: fields.text("kind"),
        version: fields.whole("version"),
        class: fields.whole("class"),
        body: bytesOf(fields, "body"),
        declaring: bytesOf(fields, "declaring"),
      };
    case "deprecate":
      return {
        case: "deprecate",
        wall: idOf(fields, "wall"),
        project: idOf(fields, "project"),
        reason: fields.text("reason"),
        kind: fields.text("kind"),
      };
    case "keep":
      return {
        case: "keep",
        wall: idOf(fields, "wall"),
        project: idOf(fields, "project"),
        reason: fields.text("reason"),
        kind: fields.text("kind"),
      };
  }
}

/** The `unrecorded` of `MoveRefused`. */
export interface UnitsUnrecorded {
  /** that units break the version moved to, that the refusal's record does not hold which, and how to have them named */
  readonly says: string;
}

export function unitsUnrecordedOf(fields: Fields): UnitsUnrecorded {
  return {
    says: fields.text("says"),
  };
}

/** The `refused` of `DeployAnswer`. */
export interface MoveRefused {
  readonly case: "refused";
  readonly wall: Id;
  /** the refusal's code */
  readonly code: string;
  readonly transaction: Id;
  /** a unit or node of the wall that breaks the version moved to, in the order of their ids */
  readonly units: readonly Id[];
  /** what the refusal says; null for a code whose unit writes no words; null from a front of an older contract, which does not name it */
  readonly says: string | null;
  /** the refusal's next step; null for a code whose unit writes no words; null from a front of an older contract, which does not name it */
  readonly next: string | null;
  /** null from a front of an older contract, which does not name it */
  readonly suggestions: readonly Suggestion[] | null;
  readonly unrecorded: UnitsUnrecorded | null;
  /** true when this is the first answer to the act's ask, false for a repeated refusal; null from a front of an older contract, which does not name it */
  readonly first: boolean | null;
  /** how many attempts the repeated refusal has had, the first refusal counted; left out for a first refusal */
  readonly count: number | null;
  /** microseconds, the writer's time of the first refusal of the history; left out for a first refusal */
  readonly firstTime: bigint | null;
  /** microseconds, the writer's time of the latest attempt of the history; left out for a first refusal */
  readonly lastTime: bigint | null;
  /** the agent that made the repeated refusal's attempts; left out for a first refusal */
  readonly actor: Id | null;
}

export function moveRefusedOf(fields: Fields): MoveRefused {
  return {
    case: "refused",
    wall: idOf(fields, "wall"),
    code: fields.text("code"),
    transaction: idOf(fields, "transaction"),
    units: idsOf(fields, "units"),
    says: !fields.has("says") || fields.isNull("says") ? null : fields.text("says"),
    next: !fields.has("next") || fields.isNull("next") ? null : fields.text("next"),
    suggestions: fields.has("suggestions") ? fields.list("suggestions").map((each) => suggestionOf(each)) : null,
    unrecorded: fields.has("unrecorded") ? unitsUnrecordedOf(fields.object("unrecorded")) : null,
    first: fields.has("first") ? fields.boolean("first") : null,
    count: fields.has("count") ? fields.number("count") : null,
    firstTime: fields.has("firstTime") ? fields.whole("firstTime") : null,
    lastTime: fields.has("lastTime") ? fields.whole("lastTime") : null,
    actor: fields.has("actor") ? idOf(fields, "actor") : null,
  };
}

/** The `refusal` of `DeployAnswer`: none, or the one the answer holds. */
export type DeployRefusal = { readonly case: "none" } | MoveRefused;

/** The answer of `POST /v1/products/{product}/walls/{wall}/deploy`. */
export interface DeployAnswer {
  readonly project: Id;
  readonly wall: Id;
  /** the environment moved: sandbox or production */
  readonly environment: Target;
  readonly applied: readonly AppliedAct[];
  readonly refusal: DeployRefusal;
  /** a kind whose declaring act is not yet signed: ask again shortly */
  readonly sealing: readonly string[];
  readonly next: readonly Step[];
  /** true when the wall holds the file's version of every kind and nothing is left to sign */
  readonly done: boolean;
  readonly kindEnds: KindEnds | null;
}

export function deployAnswerOf(fields: Fields): DeployAnswer {
  return {
    project: idOf(fields, "project"),
    wall: idOf(fields, "wall"),
    environment: wordOf(fields, "environment", ["sandbox", "production"] as const),
    applied: fields.list("applied").map((each) => appliedActOf(each)),
    refusal: fields.has("refused") ? moveRefusedOf(fields.object("refused")) : { case: "none" },
    sealing: fields.texts("sealing"),
    next: fields.list("next").map((each) => stepOf(each)),
    done: fields.boolean("done"),
    kindEnds: fields.has("kind_ends") ? kindEndsOf(fields.object("kind_ends")) : null,
  };
}

/** The answer of `POST /v1/products/{product}/walls/{wall}/acts/named`. */
export interface Translation {
  /** the body with every name an attribute and every start's version stated, as the exact text to sign and post to the acts route */
  readonly body: string;
  /** the 32 bytes the act's claim signs: the hash of the body's exact bytes */
  readonly hash: Uint8Array;
}

export function translationOf(fields: Fields): Translation {
  return {
    body: fields.text("body"),
    hash: sizedOf(fields, "hash", HASH_BYTES),
  };
}

/** One of `facts` of `NamedUnit`. */
export type NamedFactState =
  | {
      readonly case: "stated";
      /** the fact's name as it was asked */
      readonly name: string;
      /** the value as the unit encodes it, empty when the fact is not stated */
      readonly value: FactValue;
      /** the transaction that stated the fact, empty when the fact is not stated */
      readonly transaction: Id;
    }
  | {
      readonly case: "unstated";
      /** the fact's name as it was asked */
      readonly name: string;
    };

export function namedFactStateOf(fields: Fields): NamedFactState {
  switch (fields.boolean("stated")) {
    case true:
      return {
        case: "stated",
        name: fields.text("name"),
        value: factOf(fields, "value_type", "value"),
        transaction: idOf(fields, "transaction"),
      };
    case false:
      return {
        case: "unstated",
        name: fields.text("name"),
      };
  }
}

/** One of `holdings` of `NamedUnit`. */
export interface Holding {
  readonly measure: Id;
  /** the unit's balance in the measure, whole minor units, after the last transaction that moved value in it */
  readonly balance: bigint;
  readonly transaction: Id;
}

export function holdingOf(fields: Fields): Holding {
  return {
    measure: idOf(fields, "measure"),
    balance: fields.whole("balance"),
    transaction: idOf(fields, "transaction"),
  };
}

/** One of `links` of `NamedUnit`. */
export interface LinkedUnit {
  /** the name of the link the kind declares */
  readonly field: string;
  readonly unit: Id;
  readonly node: Id;
}

export function linkedUnitOf(fields: Fields): LinkedUnit {
  return {
    field: fields.text("field"),
    unit: idOf(fields, "unit"),
    node: idOf(fields, "node"),
  };
}

/** One of `facts` of `NamedVersion`. */
export interface NamedVersionFact {
  /** the fact's name as it was asked */
  readonly name: string;
  /** the value as the unit encodes it */
  readonly value: FactValue;
  /** the stance's number: asserted or taken back */
  readonly stance: Stance;
  /** the fact's line in its transaction, from 1 */
  readonly line: number;
}

export function namedVersionFactOf(fields: Fields): NamedVersionFact {
  return {
    name: fields.text("name"),
    value: factOf(fields, "value_type", "value"),
    stance: stanceIn(fields, "stance"),
    line: fields.number("line"),
  };
}

/** One of `versions` of `NamedUnit`. */
export interface NamedVersion {
  /** the version's number, from 1 */
  readonly version: number;
  readonly transaction: Id;
  /** microseconds, the time the version was made */
  readonly time: bigint;
  readonly facts: readonly NamedVersionFact[];
}

export function namedVersionOf(fields: Fields): NamedVersion {
  return {
    version: fields.number("version"),
    transaction: idOf(fields, "transaction"),
    time: fields.whole("time"),
    facts: fields.list("facts").map((each) => namedVersionFactOf(each)),
  };
}

/** The answer of `POST /v1/products/{product}/walls/{wall}/units/{unit}/named`. */
export interface NamedUnit {
  readonly unit: Id;
  /** the name of the kind the unit is realized under */
  readonly kind: string;
  /** the version of that kind the unit is pinned to */
  readonly kindVersion: number;
  readonly facts: readonly NamedFactState[];
  readonly versions: readonly NamedVersion[];
  readonly holdings: readonly Holding[];
  readonly links: readonly LinkedUnit[];
}

export function namedUnitOf(fields: Fields): NamedUnit {
  return {
    unit: idOf(fields, "unit"),
    kind: fields.text("kind"),
    kindVersion: fields.number("kind_version"),
    facts: fields.list("facts").map((each) => namedFactStateOf(each)),
    versions: fields.list("versions").map((each) => namedVersionOf(each)),
    holdings: fields.list("holdings").map((each) => holdingOf(each)),
    links: fields.list("links").map((each) => linkedUnitOf(each)),
  };
}

/** One of `changes` of `NodeMember`. */
export interface MemberChange {
  readonly transaction: Id;
  /** microseconds, the transaction's time */
  readonly time: bigint;
  /** the row's line in its transaction, from 1 */
  readonly line: number;
  /** true for a join row, false for a leave row */
  readonly joined: boolean;
  /** the row's place among the rows of its node and member, from 1 */
  readonly sequence: number;
  /** the row's place among the rows of its node, from 1 */
  readonly place: number;
  /** how many members the node has after the row */
  readonly countAfter: number;
}

export function memberChangeOf(fields: Fields): MemberChange {
  return {
    transaction: idOf(fields, "transaction"),
    time: fields.whole("time"),
    line: fields.number("line"),
    joined: fields.boolean("joined"),
    sequence: fields.number("sequence"),
    place: fields.number("place"),
    countAfter: fields.number("count_after"),
  };
}

/** One of `members` of `NodeMembers`. */
export interface NodeMember {
  /** the member's atom: record, trigger, action, transaction or node */
  readonly atom: string;
  readonly member: Id;
  /** true when the member's last row is a join */
  readonly current: boolean;
  readonly changes: readonly MemberChange[];
}

export function nodeMemberOf(fields: Fields): NodeMember {
  return {
    atom: fields.text("atom"),
    member: idOf(fields, "member"),
    current: fields.boolean("current"),
    changes: fields.list("changes").map((each) => memberChangeOf(each)),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/nodes/{node}/members`. */
export interface NodeMembers {
  readonly node: Id;
  /** the name of the kind the node is realized under */
  readonly kind: string;
  /** the version of that kind */
  readonly version: number;
  readonly members: readonly NodeMember[];
}

export function nodeMembersOf(fields: Fields): NodeMembers {
  return {
    node: idOf(fields, "node"),
    kind: fields.text("kind"),
    version: fields.number("version"),
    members: fields.list("members").map((each) => nodeMemberOf(each)),
  };
}

/** One of `units` of `KindUnits`. */
export interface KindUnit {
  readonly unit: Id;
  /** the name of the kind the unit is realized under */
  readonly kind: string;
  /** the version of that kind the unit is pinned to */
  readonly version: number;
  readonly transaction: Id;
  /** microseconds, the time of the act that started the unit */
  readonly startedAt: bigint;
}

export function kindUnitOf(fields: Fields): KindUnit {
  return {
    unit: idOf(fields, "unit"),
    kind: fields.text("kind"),
    version: fields.number("version"),
    transaction: idOf(fields, "transaction"),
    startedAt: fields.whole("startedAt"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/units`. */
export interface KindUnits {
  /** the name of the kind asked for */
  readonly kind: string;
  readonly units: readonly KindUnit[];
}

export function kindUnitsOf(fields: Fields): KindUnits {
  return {
    kind: fields.text("kind"),
    units: fields.list("units").map((each) => kindUnitOf(each)),
  };
}

/** The answer of a page of `GET /v1/products/{product}/walls/{wall}/units`. */
export interface Page {
  /** the name of the kind asked for */
  readonly kind: string;
  readonly units: readonly KindUnit[];
  /** the cursor to send as `after` for the next page, empty on the last page */
  readonly next: string | null;
}

export function pageOf(fields: Fields): Page {
  return {
    kind: fields.text("kind"),
    units: fields.list("units").map((each) => kindUnitOf(each)),
    next: cursorOf(fields, "next"),
  };
}

/** One of `kinds` of `UnitCounts`. */
export interface KindCount {
  /** the kind's name */
  readonly kind: string;
  /** how many units of the kind the read grant reaches */
  readonly units: number;
}

export function kindCountOf(fields: Fields): KindCount {
  return {
    kind: fields.text("kind"),
    units: fields.number("units"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/units/count`. */
export interface UnitCounts {
  readonly kinds: readonly KindCount[];
  /** how many units of the kinds listed the read grant reaches */
  readonly total: number;
}

export function unitCountsOf(fields: Fields): UnitCounts {
  return {
    kinds: fields.list("kinds").map((each) => kindCountOf(each)),
    total: fields.number("total"),
  };
}

/** One of `facts` of `UnitVersion`. */
export interface VersionFact {
  /** the fact's name as the declaring act stated it; null for a fact declared before names were stated, never a guess */
  readonly name: string | null;
  readonly attribute: Id;
  /** the fact's line in its transaction, from 1 */
  readonly line: number;
  /** the value as the unit encodes it */
  readonly value: FactValue;
  /** the stance's number: asserted or taken back */
  readonly stance: Stance;
}

export function versionFactOf(fields: Fields): VersionFact {
  return {
    name: fields.isNull("name") ? null : fields.text("name"),
    attribute: idOf(fields, "attribute"),
    line: fields.number("line"),
    value: factOf(fields, "value_type", "value"),
    stance: stanceIn(fields, "stance"),
  };
}

/** One of `versions` of `UnitVersions`. */
export interface UnitVersion {
  /** the version's number, from 1 */
  readonly version: number;
  readonly transaction: Id;
  /** microseconds, the time the version was made */
  readonly time: bigint;
  readonly facts: readonly VersionFact[];
}

export function unitVersionOf(fields: Fields): UnitVersion {
  return {
    version: fields.number("version"),
    transaction: idOf(fields, "transaction"),
    time: fields.whole("time"),
    facts: fields.list("facts").map((each) => versionFactOf(each)),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/units/{unit}/versions`. */
export interface UnitVersions {
  readonly unit: Id;
  /** the name of the kind the unit is realized under */
  readonly kind: string;
  /** the version of that kind the unit is pinned to */
  readonly kindVersion: number;
  readonly versions: readonly UnitVersion[];
}

export function unitVersionsOf(fields: Fields): UnitVersions {
  return {
    unit: idOf(fields, "unit"),
    kind: fields.text("kind"),
    kindVersion: fields.number("kind_version"),
    versions: fields.list("versions").map((each) => unitVersionOf(each)),
  };
}

/** The `limits` of `KindFact`. */
export interface FactLimits {
  /** a value a text is limited to; none when any value its format and length admit is allowed */
  readonly allowed: readonly string[];
  /** a character class a text admits: digit, letter, space, punctuation, line_break, tab, symbol, mark or unicode_punctuation; none for another type */
  readonly format: readonly string[];
  /** the high limit, as the low one */
  readonly high: number;
  /** the low limit as the declaration holds it: a time's micros, an amount's minor units, a length or a number */
  readonly low: number;
  /** the digits after the point a decimal holds; left out for another type */
  readonly scale: number | null;
}

export function factLimitsOf(fields: Fields): FactLimits {
  return {
    allowed: fields.texts("allowed"),
    format: fields.texts("format"),
    high: fields.number("high"),
    low: fields.number("low"),
    scale: fields.has("scale") ? fields.number("scale") : null,
  };
}

/** One of `facts` of `HeldKind`. */
export interface KindFact {
  readonly attribute: Id;
  /** the fact's name as the declaring act stated it; null for a fact declared before names were stated, never a guess */
  readonly name: string | null;
  /** true when the fact is personal data, false when it is not */
  readonly sensitive: boolean;
  /** the declared type: time, amount, text, number, decimal, yes_no or bytes; null when the wall holds no declaration */
  readonly type: string | null;
  readonly limits: FactLimits | null;
  /** true when a start must state the fact; left out when the wall holds no declaration */
  readonly required: boolean | null;
  /** how the fact is held unique among its kind's units: exact or ignoring_case; null when it is not unique */
  readonly unique: string | null;
}

export function kindFactOf(fields: Fields): KindFact {
  return {
    attribute: idOf(fields, "attribute"),
    name: fields.isNull("name") ? null : fields.text("name"),
    sensitive: fields.boolean("sensitive"),
    type: fields.isNull("type") ? null : fields.text("type"),
    limits: fields.has("limits") ? factLimitsOf(fields.object("limits")) : null,
    required: fields.has("required") ? fields.boolean("required") : null,
    unique: fields.isNull("unique") ? null : fields.text("unique"),
  };
}

/** The `per_member` of `PairBody`. */
export interface CountBody {
  /** the fewest the count allows */
  readonly lowest: number;
  /** the most the count allows; left out when there is no upper bound */
  readonly highest: number | null;
}

export function countBodyOf(fields: Fields): CountBody {
  return {
    lowest: fields.number("lowest"),
    highest: fields.has("highest") ? fields.number("highest") : null,
  };
}

/** One of `counts` of `NodeBody`. */
export interface PairBody {
  /** the state of the node */
  readonly nodeState: string;
  /** the state of the member */
  readonly memberState: string;
  readonly perNode: CountBody;
  readonly perMember: CountBody;
}

export function pairBodyOf(fields: Fields): PairBody {
  return {
    nodeState: fields.text("node_state"),
    memberState: fields.text("member_state"),
    perNode: countBodyOf(fields.object("per_node")),
    perMember: countBodyOf(fields.object("per_member")),
  };
}

/** The `node` of `HeldKind`. */
export interface NodeBody {
  /** open when a primitive act may change the kind's nodes and members, closed when only an operation may */
  readonly access: string;
  readonly state: Id;
  readonly counts: readonly PairBody[];
  /** flat: every member of a node is alike; nested: one member sits in the outer node beside the inner node */
  readonly direction: string;
  /** allowed: two nodes may hold the same members; refused: no two nodes hold exactly the same members */
  readonly duplicates: string;
  /** the kind of a nested kind's inner node, as its declaration names it; null for a flat kind */
  readonly inner: string | null;
  /** a state a member of a node of the kind may be in */
  readonly memberStates: readonly string[];
  /** a state a node of the kind may be in */
  readonly nodeStates: readonly string[];
  /** any: a pair of members may share any number of nodes; once: a pair joins once */
  readonly pairs: string;
  readonly rules: readonly KindRule[];
}

export function nodeBodyOf(fields: Fields): NodeBody {
  return {
    access: fields.text("access"),
    state: idOf(fields, "state"),
    counts: fields.list("counts").map((each) => pairBodyOf(each)),
    direction: fields.text("direction"),
    duplicates: fields.text("duplicates"),
    inner: fields.isNull("inner") ? null : fields.text("inner"),
    memberStates: fields.texts("member_states"),
    nodeStates: fields.texts("node_states"),
    pairs: fields.text("pairs"),
    rules: fields.list("rules").map((each) => kindRuleOf(each)),
  };
}

/** One of `expansion` of `OperationBody`. */
export interface ExpansionStep {
  /** what the step does as the definitions file names it: start, join, join_named, state, retract, leave, transfer or join_into */
  readonly step: string;
  /** the step as words: the unit or node it names and each fact with the parameter that gives its value */
  readonly says: string;
  /** the step's fields in the definitions file's form, with fact names where the wall states them and the measure id for a transfer's currency */
  readonly fields: Json;
}

export function expansionStepOf(fields: Fields): ExpansionStep {
  return {
    step: fields.text("step"),
    says: fields.text("says"),
    fields: fields.object("fields").toJson(),
  };
}

/** One of `parameters` of `OperationBody`. */
export interface KindParameter {
  /** the parameter's name */
  readonly name: string;
  /** a fact's type, or unit of and the name of the kind the argument must be a unit of */
  readonly holds: string;
}

export function kindParameterOf(fields: Fields): KindParameter {
  return {
    name: fields.text("name"),
    holds: fields.text("holds"),
  };
}

/** The `operation` of `HeldKind`. */
export interface OperationBody {
  readonly parameters: readonly KindParameter[];
  readonly expansion: readonly ExpansionStep[];
  readonly guards: readonly KindRule[];
}

export function operationBodyOf(fields: Fields): OperationBody {
  return {
    parameters: fields.list("parameters").map((each) => kindParameterOf(each)),
    expansion: fields.list("expansion").map((each) => expansionStepOf(each)),
    guards: fields.list("guards").map((each) => kindRuleOf(each)),
  };
}

/** One of `steps` of `RecordBody`. */
export interface Transition {
  /** the state the step leaves */
  readonly from: string;
  /** the state the step reaches */
  readonly to: string;
}

export function transitionOf(fields: Fields): Transition {
  return {
    from: fields.text("from"),
    to: fields.text("to"),
  };
}

/** The `value` of `RecordBody`. */
export interface ValueBody {
  /** a measure the units may hold value in */
  readonly measures: readonly Id[];
  /** allowed or refused: whether a unit may go below zero */
  readonly owe: string;
  /** allowed or refused: whether a unit may go above zero */
  readonly hold: string;
}

export function valueBodyOf(fields: Fields): ValueBody {
  return {
    measures: idsOf(fields, "measures"),
    owe: fields.text("owe"),
    hold: fields.text("hold"),
  };
}

/** The `record` of `HeldKind`. */
export interface RecordBody {
  /** open when a primitive act may change the kind's units, closed when only an operation may */
  readonly access: string;
  readonly state: Id;
  /** the state a unit starts in */
  readonly first: string;
  readonly steps: readonly Transition[];
  readonly rules: readonly KindRule[];
  readonly value: ValueBody | null;
}

export function recordBodyOf(fields: Fields): RecordBody {
  return {
    access: fields.text("access"),
    state: idOf(fields, "state"),
    first: fields.text("first"),
    steps: fields.list("steps").map((each) => transitionOf(each)),
    rules: fields.list("rules").map((each) => kindRuleOf(each)),
    value: fields.has("value") ? valueBodyOf(fields.object("value")) : null,
  };
}

/** One of `effects` of `TransactionBody`. */
export interface KindEffect {
  /** value, fact or membership */
  readonly effect: string;
  /** the effect's number */
  readonly number: number;
}

export function kindEffectOf(fields: Fields): KindEffect {
  return {
    effect: fields.text("effect"),
    number: fields.number("number"),
  };
}

/** The `transaction_kind` of `HeldKind`. */
export interface TransactionBody {
  /** whole: an act is applied whole or refused whole */
  readonly atomicity: string;
  readonly effects: readonly KindEffect[];
}

export function transactionBodyOf(fields: Fields): TransactionBody {
  return {
    atomicity: fields.text("atomicity"),
    effects: fields.list("effects").map((each) => kindEffectOf(each)),
  };
}

/** One of `kinds` of `OrganizationKinds`. */
export interface HeldKind {
  /** the class's number */
  readonly classNumber: number;
  /** the class: entity, membership, operation, transaction, agent or trigger */
  readonly className: string;
  /** the kind's name */
  readonly name: string;
  /** the version in force */
  readonly version: number;
  readonly transaction: Id;
  /** declared when the wall's own act declared the version, moved when the act moved the wall to the project's version */
  readonly carried: string;
  readonly facts: readonly KindFact[];
  readonly end: KindEnd | null;
  readonly node: NodeBody | null;
  readonly operation: OperationBody | null;
  readonly record: RecordBody | null;
  readonly transactionKind: TransactionBody | null;
}

export function heldKindOf(fields: Fields): HeldKind {
  return {
    classNumber: fields.number("class"),
    className: fields.text("class_name"),
    name: fields.text("name"),
    version: fields.number("version"),
    transaction: idOf(fields, "transaction"),
    carried: fields.text("carried"),
    facts: fields.list("facts").map((each) => kindFactOf(each)),
    end: fields.has("end") ? kindEndOf(fields.object("end")) : null,
    node: fields.has("node") ? nodeBodyOf(fields.object("node")) : null,
    operation: fields.has("operation") ? operationBodyOf(fields.object("operation")) : null,
    record: fields.has("record") ? recordBodyOf(fields.object("record")) : null,
    transactionKind: fields.has("transaction_kind") ? transactionBodyOf(fields.object("transaction_kind")) : null,
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/kinds`. */
export interface OrganizationKinds {
  readonly organization: Id;
  readonly kinds: readonly HeldKind[];
}

export function organizationKindsOf(fields: Fields): OrganizationKinds {
  return {
    organization: idOf(fields, "wall"),
    kinds: fields.list("kinds").map((each) => heldKindOf(each)),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/heads/{number}`. */
export interface SignedHead {
  readonly organization: Id;
  /** the commit's number in the wall, from 1 */
  readonly number: number;
  /** the head of the commit's block, 32 bytes */
  readonly head: Uint8Array;
  /** the Ed25519 signature over the wall, the number and the head, 64 bytes */
  readonly signature: Uint8Array;
}

export function signedHeadOf(fields: Fields): SignedHead {
  return {
    organization: idOf(fields, "wall"),
    number: fields.number("number"),
    head: sizedOf(fields, "head", HASH_BYTES),
    signature: sizedOf(fields, "signature", SIGNATURE_BYTES),
  };
}

/** One of `facts` of `SealedAction`. */
export interface SealedFact {
  readonly attribute: Id;
  /** the number of the value's type */
  readonly valueType: number;
  /** the value as the unit encodes it */
  readonly value: Uint8Array;
}

export function sealedFactOf(fields: Fields): SealedFact {
  return {
    attribute: idOf(fields, "attribute"),
    valueType: fields.number("value_type"),
    value: bytesOf(fields, "value"),
  };
}

/** The `action` of `KindDeclaring`. */
export interface SealedAction {
  readonly id: Id;
  readonly trigger: Id;
  readonly node: Id;
  /** microseconds, the time of the act */
  readonly time: bigint;
  /** the name of the kind the action is realized under */
  readonly kind: string;
  /** the version of that kind */
  readonly kindVersion: number;
  /** the action's leaf, 32 bytes */
  readonly leaf: Uint8Array;
  readonly facts: readonly SealedFact[];
}

export function sealedActionOf(fields: Fields): SealedAction {
  return {
    id: idOf(fields, "id"),
    trigger: idOf(fields, "trigger"),
    node: idOf(fields, "node"),
    time: fields.whole("time"),
    kind: fields.text("kind"),
    kindVersion: fields.number("kind_version"),
    leaf: sizedOf(fields, "leaf", HASH_BYTES),
    facts: fields.list("facts").map((each) => sealedFactOf(each)),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/kinds/{kind}/declaring`. */
export interface KindDeclaring {
  readonly organization: Id;
  /** the name of the kind asked for */
  readonly kind: string;
  /** the version of the kind in force */
  readonly version: number;
  readonly transaction: Id;
  readonly action: SealedAction;
  readonly block: SealedBlock;
  readonly proof: LeafProof;
  /** the sealer's Ed25519 signature of the block's head, 64 bytes */
  readonly signature: Uint8Array;
  /** the whole sealed act as the record writes it, which a wall carries to be founded or moved under the project */
  readonly encoded: Uint8Array;
}

export function kindDeclaringOf(fields: Fields): KindDeclaring {
  return {
    organization: idOf(fields, "wall"),
    kind: fields.text("kind"),
    version: fields.number("version"),
    transaction: idOf(fields, "transaction"),
    action: sealedActionOf(fields.object("action")),
    block: sealedBlockOf(fields.object("block")),
    proof: leafProofOf(fields.object("proof")),
    signature: sizedOf(fields, "signature", SIGNATURE_BYTES),
    encoded: bytesOf(fields, "encoded"),
  };
}

/** The `environment_wall` of `PlaceAnswer`. */
export interface Home {
  readonly wall: Id;
  readonly agent: Id;
}

export function homeOf(fields: Fields): Home {
  return {
    wall: idOf(fields, "wall"),
    agent: idOf(fields, "agent"),
  };
}

/** The answer of `GET /v1/keys/{key}/place`. */
export interface PlaceAnswer {
  readonly key: Id;
  /** the key's name: its actor's name, left out for a key begun before keys carried metadata */
  readonly name: string | null;
  /** the key's technical name: sreg_key_test_ or sreg_key_prod_ and 24 letters */
  readonly keyName: string;
  /** why the key was made; null for a key begun before keys carried metadata */
  readonly reason: string | null;
  /** the developer who ordered the key; null for a key begun before keys carried metadata */
  readonly developer: Id | null;
  /** the key's actor tag; null for a key begun before keys carried metadata */
  readonly tag: string | null;
  /** the key's role; null for a key begun before keys carried metadata */
  readonly role: string | null;
  /** the key's environment: sandbox or production */
  readonly environment: Target;
  readonly origin: Id;
  /** null from a front of an older contract, which does not name it */
  readonly product: Id | null;
  readonly project: Home;
  readonly environmentWall: Home | null;
}

export function placeAnswerOf(fields: Fields): PlaceAnswer {
  return {
    key: idOf(fields, "key"),
    name: fields.isNull("name") ? null : fields.text("name"),
    keyName: fields.text("key_name"),
    reason: fields.isNull("reason") ? null : fields.text("reason"),
    developer: fields.has("developer") ? idOf(fields, "developer") : null,
    tag: fields.isNull("tag") ? null : fields.text("tag"),
    role: fields.isNull("role") ? null : fields.text("role"),
    environment: wordOf(fields, "environment", ["sandbox", "production"] as const),
    origin: idOf(fields, "origin"),
    product: fields.has("product") ? idOf(fields, "product") : null,
    project: homeOf(fields.object("project")),
    environmentWall: fields.has("environment_wall") ? homeOf(fields.object("environment_wall")) : null,
  };
}

/** The answer of `POST /v1/platform/products/{product}/keys`. */
export interface IssuedKey {
  readonly key: Id;
  /** the key's name: the actor's name */
  readonly name: string;
  /** the key's technical name: sreg_key_test_ or sreg_key_prod_ and 24 letters */
  readonly keyName: string;
  /** why the key was made */
  readonly reason: string;
  readonly developer: Id;
  /** the key's actor tag */
  readonly tag: string;
  /** the key's role */
  readonly role: string;
  /** the key's environment: sandbox or production */
  readonly environment: Target;
  /** the secret, shown in this answer and no other */
  readonly secret: SecretKey;
  /** the secret's text, to be taken once and saved: nothing here holds it after */
  readonly text: ShownOnce;
}

export function issuedKeyOf(fields: Fields): IssuedKey {
  return {
    key: idOf(fields, "key"),
    name: fields.text("name"),
    keyName: fields.text("key_name"),
    reason: fields.text("reason"),
    developer: idOf(fields, "developer"),
    tag: fields.text("tag"),
    role: fields.text("role"),
    environment: wordOf(fields, "environment", ["sandbox", "production"] as const),
    secret: secretOf(fields, "secret"),
    text: shownOnceOf(fields, "secret"),
  };
}

/** The answer of `POST /v1/platform/products/{product}/keys/{key}/end`. */
export interface ListedKey {
  readonly key: Id;
  /** the key's name: its actor's name, left out for a key begun before keys carried metadata */
  readonly name: string | null;
  /** the key's technical name: sreg_key_test_ or sreg_key_prod_ and 24 letters */
  readonly keyName: string;
  /** why the key was made, left out for a key begun before keys carried metadata */
  readonly reason: string | null;
  /** the developer who ordered the key, left out for a key begun before keys carried metadata */
  readonly developer: Id | null;
  /** the key's actor tag, left out for a key begun before keys carried metadata */
  readonly tag: string | null;
  /** the key's role, left out for a key begun before keys carried metadata */
  readonly role: string | null;
  /** the key's environment: sandbox or production */
  readonly environment: Target;
  /** microseconds since 1970 at which the key began */
  readonly began: bigint;
  /** microseconds since 1970 at which the key ended, left out while it stands */
  readonly ended: bigint | null;
}

export function listedKeyOf(fields: Fields): ListedKey {
  return {
    key: idOf(fields, "key"),
    name: fields.isNull("name") ? null : fields.text("name"),
    keyName: fields.text("key_name"),
    reason: fields.isNull("reason") ? null : fields.text("reason"),
    developer: fields.has("developer") ? idOf(fields, "developer") : null,
    tag: fields.isNull("tag") ? null : fields.text("tag"),
    role: fields.isNull("role") ? null : fields.text("role"),
    environment: wordOf(fields, "environment", ["sandbox", "production"] as const),
    began: fields.whole("began"),
    ended: fields.has("ended") ? fields.whole("ended") : null,
  };
}

/** The answer of `GET /v1/platform/products/{product}/keys`. */
export interface KeyList {
  readonly product: Id;
  readonly keys: readonly ListedKey[];
}

export function keyListOf(fields: Fields): KeyList {
  return {
    product: idOf(fields, "product"),
    keys: fields.list("keys").map((each) => listedKeyOf(each)),
  };
}

/** The answer of `POST /v1/platform/products/{product}/delete`, `POST /v1/platform/products/{product}/admin/delete`. */
export interface ProductDeleted {
  readonly product: Id;
  /** the product's state: closed */
  readonly state: "closed";
}

export function productDeletedOf(fields: Fields): ProductDeleted {
  return {
    product: idOf(fields, "product"),
    state: wordOf(fields, "state", ["closed"] as const),
  };
}

/** The `acts` of `Usage`. */
export interface UsageMeter {
  /** ISO 8601 UTC time of the read */
  readonly measuredAt: string;
  /** where the meter's counter comes from */
  readonly source: string;
  /** measured when the value is a measured counter, pending when its roll-up has not finished, unknown when no counter exists */
  readonly status: string;
  /** the unit: bytes, seconds or count */
  readonly unit: string;
  /** the measured number in the meter's unit; null when the meter is pending or unknown */
  readonly value: number | null;
}

export function usageMeterOf(fields: Fields): UsageMeter {
  return {
    measuredAt: fields.text("measuredAt"),
    source: fields.text("source"),
    status: fields.text("status"),
    unit: fields.text("unit"),
    value: fields.isNull("value") ? null : fields.number("value"),
  };
}

/** One of `days` of `Usage`. */
export interface UsageDay {
  readonly acts: UsageMeter;
  readonly awakeSeconds: UsageMeter;
  readonly clientErrors: UsageMeter;
  readonly cpuSeconds: UsageMeter;
  readonly egressBytes: UsageMeter;
  /** ISO 8601 UTC time: the next UTC midnight, or the read's time for the period's last day */
  readonly end: string;
  readonly headStoreBytes: UsageMeter;
  readonly inboundBytes: UsageMeter;
  readonly pausedSeconds: UsageMeter;
  readonly reads: UsageMeter;
  readonly requests: UsageMeter;
  readonly serverErrors: UsageMeter;
  /** ISO 8601 UTC time: the day's UTC midnight, or the period's start for its first day */
  readonly start: string;
  readonly writes: UsageMeter;
}

export function usageDayOf(fields: Fields): UsageDay {
  return {
    acts: usageMeterOf(fields.object("acts")),
    awakeSeconds: usageMeterOf(fields.object("awakeSeconds")),
    clientErrors: usageMeterOf(fields.object("clientErrors")),
    cpuSeconds: usageMeterOf(fields.object("cpuSeconds")),
    egressBytes: usageMeterOf(fields.object("egressBytes")),
    end: fields.text("end"),
    headStoreBytes: usageMeterOf(fields.object("headStoreBytes")),
    inboundBytes: usageMeterOf(fields.object("inboundBytes")),
    pausedSeconds: usageMeterOf(fields.object("pausedSeconds")),
    reads: usageMeterOf(fields.object("reads")),
    requests: usageMeterOf(fields.object("requests")),
    serverErrors: usageMeterOf(fields.object("serverErrors")),
    start: fields.text("start"),
    writes: usageMeterOf(fields.object("writes")),
  };
}

/** The `lastPauseAt` of `Usage`. */
export interface UsageTimeMeter {
  /** ISO 8601 UTC time of the read */
  readonly measuredAt: string;
  /** where the meter's counter comes from */
  readonly source: string;
  /** measured when the value is a measured time, pending when its roll-up has not finished, unknown when no counter exists */
  readonly status: string;
  /** the unit: time */
  readonly unit: string;
  /** ISO 8601 UTC time of the event; null when there is none */
  readonly value: string | null;
}

export function usageTimeMeterOf(fields: Fields): UsageTimeMeter {
  return {
    measuredAt: fields.text("measuredAt"),
    source: fields.text("source"),
    status: fields.text("status"),
    unit: fields.text("unit"),
    value: fields.isNull("value") ? null : fields.text("value"),
  };
}

/** The `period` of `Usage`. */
export interface UsagePeriod {
  /** ISO 8601 UTC time: the read's time */
  readonly end: string;
  /** ISO 8601 UTC time: the start of the current UTC calendar month */
  readonly start: string;
}

export function usagePeriodOf(fields: Fields): UsagePeriod {
  return {
    end: fields.text("end"),
    start: fields.text("start"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/usage`. */
export interface Usage {
  readonly acts: UsageMeter;
  readonly awakeSeconds: UsageMeter;
  readonly clientErrors: UsageMeter;
  readonly cpuSeconds: UsageMeter;
  readonly databaseBytes: UsageMeter;
  readonly days: readonly UsageDay[];
  readonly egressBytes: UsageMeter;
  readonly headStoreBytes: UsageMeter;
  readonly inboundBytes: UsageMeter;
  readonly lastPauseAt: UsageTimeMeter;
  readonly lastWakeAt: UsageTimeMeter;
  readonly monthlyActiveUsers: UsageMeter;
  readonly pausedSeconds: UsageMeter;
  readonly period: UsagePeriod;
  readonly reads: UsageMeter;
  readonly requests: UsageMeter;
  readonly serverErrors: UsageMeter;
  readonly writes: UsageMeter;
}

export function usageOf(fields: Fields): Usage {
  return {
    acts: usageMeterOf(fields.object("acts")),
    awakeSeconds: usageMeterOf(fields.object("awakeSeconds")),
    clientErrors: usageMeterOf(fields.object("clientErrors")),
    cpuSeconds: usageMeterOf(fields.object("cpuSeconds")),
    databaseBytes: usageMeterOf(fields.object("databaseBytes")),
    days: fields.list("days").map((each) => usageDayOf(each)),
    egressBytes: usageMeterOf(fields.object("egressBytes")),
    headStoreBytes: usageMeterOf(fields.object("headStoreBytes")),
    inboundBytes: usageMeterOf(fields.object("inboundBytes")),
    lastPauseAt: usageTimeMeterOf(fields.object("lastPauseAt")),
    lastWakeAt: usageTimeMeterOf(fields.object("lastWakeAt")),
    monthlyActiveUsers: usageMeterOf(fields.object("monthlyActiveUsers")),
    pausedSeconds: usageMeterOf(fields.object("pausedSeconds")),
    period: usagePeriodOf(fields.object("period")),
    reads: usageMeterOf(fields.object("reads")),
    requests: usageMeterOf(fields.object("requests")),
    serverErrors: usageMeterOf(fields.object("serverErrors")),
    writes: usageMeterOf(fields.object("writes")),
  };
}

/** One of `updates` of `ActRow`. */
export interface KindUpdate {
  /** declared, moved, data_step (a move whose act brings units to the version), deprecated, end_moved, retired, kept (put back in force) or rollback */
  readonly tag: "declared" | "moved" | "data_step" | "deprecated" | "end_moved" | "retired" | "kept" | "rollback";
  /** the name of the kind updated */
  readonly kind: string;
  /** the version declared or moved to; left out for a step of a kind's end */
  readonly version: number | null;
  /** the earlier version whose body a rollback's version restores; left out for any other update */
  readonly restores: number | null;
  /** microseconds, the end a moved end states, or when a retired kind retired; left out for any other update */
  readonly ends: bigint | null;
  /** why the update is made, as its act states it; null when the deploy that made it stated no reason */
  readonly reason: string | null;
}

export function kindUpdateOf(fields: Fields): KindUpdate {
  return {
    tag: wordOf(fields, "tag", ["declared", "moved", "data_step", "deprecated", "end_moved", "retired", "kept", "rollback"] as const),
    kind: fields.text("kind"),
    version: fields.has("version") ? fields.number("version") : null,
    restores: fields.has("restores") ? fields.number("restores") : null,
    ends: fields.has("ends") ? fields.whole("ends") : null,
    reason: fields.isNull("reason") ? null : fields.text("reason"),
  };
}

/** One of `acts` of `ActsList`. */
export interface ActRow {
  readonly id: Id;
  /** ISO 8601 UTC time of the act */
  readonly at: string;
  readonly agent: Id;
  /** accepted or refused */
  readonly outcome: "accepted" | "refused";
  /** the refusal code, null for an accepted act */
  readonly code: string | null;
  /** what the refusal says, empty for an accepted act */
  readonly words: string;
  /** the next step of the refusal, empty for an accepted act */
  readonly next: string;
  /** the name of the operation kind the act called; null when it called none or its stored command does not read back, which the act's outcome tells apart */
  readonly called: string | null;
  /** the operation the act called, such as start, state, join or move; null when its content was not one operation */
  readonly operation: string | null;
  /** every unit operation the act called, in ascending order; empty when it called none */
  readonly operations: readonly string[];
  /** null from a front of an older contract, which does not name it */
  readonly updates: readonly KindUpdate[] | null;
}

export function actRowOf(fields: Fields): ActRow {
  return {
    id: idOf(fields, "id"),
    at: fields.text("at"),
    agent: idOf(fields, "agent"),
    outcome: wordOf(fields, "outcome", ["accepted", "refused"] as const),
    code: fields.isNull("code") ? null : fields.text("code"),
    words: fields.text("words"),
    next: fields.text("next"),
    called: fields.isNull("called") ? null : fields.text("called"),
    operation: fields.isNull("operation") ? null : fields.text("operation"),
    operations: fields.texts("operations"),
    updates: fields.has("updates") ? fields.list("updates").map((each) => kindUpdateOf(each)) : null,
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/acts`. */
export interface ActsList {
  readonly acts: readonly ActRow[];
  /** the cursor to send as `after` for the next page, empty on the last page */
  readonly next: string | null;
}

export function actsListOf(fields: Fields): ActsList {
  return {
    acts: fields.list("acts").map((each) => actRowOf(each)),
    next: cursorOf(fields, "next"),
  };
}

/** One of `codes` of `ActCounts`. */
export interface CodeCount {
  /** how many refused acts of the window hold the code */
  readonly acts: number;
  /** the refusal code */
  readonly code: string;
}

export function codeCountOf(fields: Fields): CodeCount {
  return {
    acts: fields.number("acts"),
    code: fields.text("code"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/acts/count`. */
export interface ActCounts {
  /** how many acts of the window were accepted */
  readonly accepted: number;
  readonly codes: readonly CodeCount[];
  /** ISO 8601 UTC second the window starts at, included */
  readonly from: string;
  /** how many acts of the window were refused */
  readonly refused: number;
  /** ISO 8601 UTC second the window ends at, included */
  readonly to: string;
}

export function actCountsOf(fields: Fields): ActCounts {
  return {
    accepted: fields.number("accepted"),
    codes: fields.list("codes").map((each) => codeCountOf(each)),
    from: fields.text("from"),
    refused: fields.number("refused"),
    to: fields.text("to"),
  };
}

/** One of `deliveries` of `Webhook`. */
export interface Delivery {
  /** ISO 8601 UTC time of the delivery */
  readonly at: string;
  /** delivered or failed */
  readonly outcome: "delivered" | "failed";
  /** the endpoint's HTTP status, null when none answered */
  readonly httpStatus: number | null;
  /** how many attempts this delivery took */
  readonly attempts: number;
}

export function deliveryOf(fields: Fields): Delivery {
  return {
    at: fields.text("at"),
    outcome: wordOf(fields, "outcome", ["delivered", "failed"] as const),
    httpStatus: fields.isNull("httpStatus") ? null : fields.number("httpStatus"),
    attempts: fields.number("attempts"),
  };
}

/** The answer of `POST /v1/products/{product}/walls/{wall}/webhooks`, `POST /v1/products/{product}/walls/{wall}/webhooks/{endpoint}/enable`. */
export interface Webhook {
  readonly id: Id;
  /** the endpoint address */
  readonly url: string;
  readonly signingKeyId: Id;
  readonly deliveries: readonly Delivery[];
}

export function webhookOf(fields: Fields): Webhook {
  return {
    id: idOf(fields, "id"),
    url: fields.text("url"),
    signingKeyId: idOf(fields, "signingKeyId"),
    deliveries: fields.list("deliveries").map((each) => deliveryOf(each)),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/webhooks`. */
export interface Webhooks {
  readonly webhooks: readonly Webhook[];
}

export function webhooksOf(fields: Fields): Webhooks {
  return {
    webhooks: fields.list("webhooks").map((each) => webhookOf(each)),
  };
}

/** One of `checks` of `ReadinessRun`. */
export interface ReadinessCheck {
  /** the check's number, from 1 to 6 */
  readonly number: number;
  /** passed or failed */
  readonly outcome: "passed" | "failed";
  /** what the check measured or why it is not measured */
  readonly words: string;
}

export function readinessCheckOf(fields: Fields): ReadinessCheck {
  return {
    number: fields.number("number"),
    outcome: wordOf(fields, "outcome", ["passed", "failed"] as const),
    words: fields.text("words"),
  };
}

/** The answer of `POST /v1/products/{product}/walls/{wall}/readiness-runs`. */
export interface ReadinessRun {
  readonly id: Id;
  /** the kind version measured */
  readonly version: number;
  /** ISO 8601 UTC time the run opened */
  readonly openedAt: string;
  /** ISO 8601 UTC time the run closed, null while open */
  readonly closedAt: string | null;
  readonly checks: readonly ReadinessCheck[];
}

export function readinessRunOf(fields: Fields): ReadinessRun {
  return {
    id: idOf(fields, "id"),
    version: fields.number("version"),
    openedAt: fields.text("openedAt"),
    closedAt: fields.isNull("closedAt") ? null : fields.text("closedAt"),
    checks: fields.list("checks").map((each) => readinessCheckOf(each)),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/readiness-runs`. */
export interface ReadinessRuns {
  readonly runs: readonly ReadinessRun[];
}

export function readinessRunsOf(fields: Fields): ReadinessRuns {
  return {
    runs: fields.list("runs").map((each) => readinessRunOf(each)),
  };
}

/** One of `tables` of `ExportMade`. */
export interface ExportTable {
  /** the kind's name */
  readonly kind: string;
  /** the table that holds the kind's current rows */
  readonly table: string;
  /** the table that holds the kind's version history */
  readonly historyTable: string;
  /** how many current rows the kind holds */
  readonly rows: number;
}

export function exportTableOf(fields: Fields): ExportTable {
  return {
    kind: fields.text("kind"),
    table: fields.text("table"),
    historyTable: fields.text("historyTable"),
    rows: fields.number("rows"),
  };
}

/** The answer of `POST /v1/products/{product}/walls/{wall}/exports`. */
export interface ExportMade {
  readonly id: Id;
  /** ISO 8601 UTC time the export was made */
  readonly madeAt: string;
  readonly tables: readonly ExportTable[];
  /** where the export file downloads from */
  readonly download: string;
}

export function exportMadeOf(fields: Fields): ExportMade {
  return {
    id: idOf(fields, "id"),
    madeAt: fields.text("madeAt"),
    tables: fields.list("tables").map((each) => exportTableOf(each)),
    download: fields.text("download"),
  };
}

/** One of `transactions` of `ExportHistory`. */
export interface ExportTransaction {
  /** the hash of the command the trigger's claim signs, 32 bytes */
  readonly command: Uint8Array;
  readonly id: Id;
  /** the transaction's leaf, 32 bytes */
  readonly leaf: Uint8Array;
  /** the number of the block that seals the transaction */
  readonly sequence: number;
  readonly trigger: Id;
}

export function exportTransactionOf(fields: Fields): ExportTransaction {
  return {
    command: sizedOf(fields, "command", HASH_BYTES),
    id: idOf(fields, "id"),
    leaf: sizedOf(fields, "leaf", HASH_BYTES),
    sequence: fields.number("sequence"),
    trigger: idOf(fields, "trigger"),
  };
}

/** The `history` of `ExportDump`. */
export interface ExportHistory {
  readonly blocks: readonly SealedBlock[];
  readonly heads: readonly SignedHead[];
  readonly transactions: readonly ExportTransaction[];
}

export function exportHistoryOf(fields: Fields): ExportHistory {
  return {
    blocks: fields.list("blocks").map((each) => sealedBlockOf(each)),
    heads: fields.list("heads").map((each) => signedHeadOf(each)),
    transactions: fields.list("transactions").map((each) => exportTransactionOf(each)),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/exports/{through}`. */
export interface ExportDump {
  /** the dump's format version, 1 or 2, as the query asked */
  readonly format: number;
  readonly history: ExportHistory | null;
  /** one Postgres statement, without its closing semicolon; the dump file is each followed by a semicolon and a newline, in order */
  readonly statements: readonly string[];
  /** the act of the wall's sequence the dump is read through: every applied act at or before it, none after */
  readonly through: number;
  readonly wall: Id;
}

export function exportDumpOf(fields: Fields): ExportDump {
  return {
    format: fields.number("format"),
    history: fields.has("history") ? exportHistoryOf(fields.object("history")) : null,
    statements: fields.texts("statements"),
    through: fields.number("through"),
    wall: idOf(fields, "wall"),
  };
}

/** The answer of `POST /v1/products/{product}/walls/{wall}/verify`. */
export interface Verified {
  /** record or act */
  readonly kind: "record" | "act";
  readonly id: Id;
  /** ISO 8601 UTC time of the act the head sealed */
  readonly headSealedAt: string;
  /** the signed head's 32 bytes */
  readonly headRoot: Uint8Array;
  /** true when the wall's seal holds and the subject is under the head */
  readonly holds: boolean;
  /** what the check found */
  readonly words: string;
}

export function verifiedOf(fields: Fields): Verified {
  return {
    kind: wordOf(fields, "kind", ["record", "act"] as const),
    id: idOf(fields, "id"),
    headSealedAt: fields.text("headSealedAt"),
    headRoot: sizedOf(fields, "headRoot", HASH_BYTES),
    holds: fields.boolean("holds"),
    words: fields.text("words"),
  };
}

/** The `carried` of `DeployRow`. */
export interface DeployedKind {
  /** declare_kind or move */
  readonly act: string;
  /** the kind the act declares or moves to */
  readonly kind: string;
  /** the version of the kind the act declares or moves to */
  readonly version: number;
}

export function deployedKindOf(fields: Fields): DeployedKind {
  return {
    act: fields.text("act"),
    kind: fields.text("kind"),
    version: fields.number("version"),
  };
}

/** One of `deploys` of `DeployList`. */
export interface DeployRow {
  readonly agent: Id;
  /** ISO 8601 UTC time of the act */
  readonly at: string;
  readonly carried: DeployedKind | null;
  /** the refusal's code, null for an applied act */
  readonly code: string | null;
  /** the key that signed the act; left out for an act a kind of the wall caused, which no key signs */
  readonly key: Id | null;
  /** the refusal's next step; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it */
  readonly next: string | null;
  /** applied or refused */
  readonly outcome: string;
  /** what the refusal says; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it */
  readonly says: string | null;
  readonly transaction: Id;
  /** null from a front of an older contract, which does not name it */
  readonly updates: readonly KindUpdate[] | null;
}

export function deployRowOf(fields: Fields): DeployRow {
  return {
    agent: idOf(fields, "agent"),
    at: fields.text("at"),
    carried: fields.has("carried") ? deployedKindOf(fields.object("carried")) : null,
    code: fields.isNull("code") ? null : fields.text("code"),
    key: fields.has("key") ? idOf(fields, "key") : null,
    next: !fields.has("next") || fields.isNull("next") ? null : fields.text("next"),
    outcome: fields.text("outcome"),
    says: !fields.has("says") || fields.isNull("says") ? null : fields.text("says"),
    transaction: idOf(fields, "transaction"),
    updates: fields.has("updates") ? fields.list("updates").map((each) => kindUpdateOf(each)) : null,
  };
}

/** One of `retired` of `DeployList`. */
export interface RetiredKind {
  readonly transaction: Id;
  readonly update: KindUpdate;
}

export function retiredKindOf(fields: Fields): RetiredKind {
  return {
    transaction: idOf(fields, "transaction"),
    update: kindUpdateOf(fields.object("update")),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/deploys`. */
export interface DeployList {
  readonly wall: Id;
  readonly deploys: readonly DeployRow[];
  /** null from a front of an older contract, which does not name it */
  readonly retired: readonly RetiredKind[] | null;
}

export function deployListOf(fields: Fields): DeployList {
  return {
    wall: idOf(fields, "wall"),
    deploys: fields.list("deploys").map((each) => deployRowOf(each)),
    retired: fields.has("retired") ? fields.list("retired").map((each) => retiredKindOf(each)) : null,
  };
}

/** One of `clients` of `WallTelemetry`. */
export interface ClientRequests {
  /** the header's text, at most 128 characters; null when it was not sent as text */
  readonly name: string | null;
  /** requests of the client */
  readonly requests: number;
  /** what the request's user-agent header held: named, none or not text */
  readonly sent: string;
}

export function clientRequestsOf(fields: Fields): ClientRequests {
  return {
    name: fields.isNull("name") ? null : fields.text("name"),
    requests: fields.number("requests"),
    sent: fields.text("sent"),
  };
}

/** One of `keys` of `WallTelemetry`. */
export interface KeyRequests {
  readonly agent: Id;
  readonly key: Id;
  /** requests a second the key's environment allows; null when it states no limit */
  readonly limit: number | null;
  /** requests of the key refused because it had made its limit in the second */
  readonly overLimit: number;
  /** the most requests of the key in one second */
  readonly peak: number;
  /** proofs of the key that held */
  readonly proven: number;
  /** requests of the key within its limit, every one when its environment states no limit */
  readonly within: number;
}

export function keyRequestsOf(fields: Fields): KeyRequests {
  return {
    agent: idOf(fields, "agent"),
    key: idOf(fields, "key"),
    limit: fields.isNull("limit") ? null : fields.number("limit"),
    overLimit: fields.number("overLimit"),
    peak: fields.number("peak"),
    proven: fields.number("proven"),
    within: fields.number("within"),
  };
}

/** One of `refusedProofs` of `WallTelemetry`. */
export interface RefusedProofs {
  /** the refusal's code */
  readonly code: string;
  /** proofs refused with the code */
  readonly refused: number;
}

export function refusedProofsOf(fields: Fields): RefusedProofs {
  return {
    code: fields.text("code"),
    refused: fields.number("refused"),
  };
}

/** One of `requests` of `WallTelemetry`. */
export interface RequestRow {
  /** the agent the request's proof proved; null when no proof held */
  readonly agent: string | null;
  /** when the request was answered, in microseconds: for a request a proof proved, the database's time its line was kept in the wall's request log; for one no proof proved, the front's */
  readonly at: bigint;
  /** the user-agent header's text, at most 128 characters; null when it was not sent as text */
  readonly client: string | null;
  readonly id: Id;
  /** the key the request's proof proved with; null when no proof held */
  readonly key: string | null;
  /** the request's method, at most 16 characters */
  readonly method: string;
  /** the route's method and path as the contract lists them; null for a request no route has */
  readonly route: string | null;
  /** what the request's user-agent header held: named, none or not text */
  readonly sent: string;
  /** the reply's HTTP status */
  readonly status: number;
  /** the time the front took to answer, in microseconds, from the request read whole to its reply */
  readonly took: bigint;
}

export function requestRowOf(fields: Fields): RequestRow {
  return {
    agent: fields.isNull("agent") ? null : fields.text("agent"),
    at: fields.whole("at"),
    client: fields.isNull("client") ? null : fields.text("client"),
    id: idOf(fields, "id"),
    key: fields.isNull("key") ? null : fields.text("key"),
    method: fields.text("method"),
    route: fields.isNull("route") ? null : fields.text("route"),
    sent: fields.text("sent"),
    status: fields.number("status"),
    took: fields.whole("took"),
  };
}

/** One of `classes` of `RouteRequests`. */
export interface StatusClassRequests {
  /** the status class: 1xx, 2xx, 3xx, 4xx or 5xx */
  readonly class: string;
  /** requests answered with a status of the class */
  readonly requests: number;
}

export function statusClassRequestsOf(fields: Fields): StatusClassRequests {
  return {
    class: fields.text("class"),
    requests: fields.number("requests"),
  };
}

/** One of `routes` of `WallTelemetry`. */
export interface RouteRequests {
  readonly classes: readonly StatusClassRequests[];
  /** requests refused because their key had made its limit in the second */
  readonly overLimit: number;
  /** the median time the front took, in microseconds; null for no request */
  readonly p50: bigint | null;
  /** the 95th percentile of the time the front took, in microseconds; null for no request */
  readonly p95: bigint | null;
  /** the 99th percentile of the time the front took, in microseconds; null for no request */
  readonly p99: bigint | null;
  /** requests answered since the front started */
  readonly requests: number;
  /** the route's method and path as the contract lists them; null for requests no route has or a gate timeout whose request head named no route */
  readonly route: string | null;
  /** requests whose body did not come within the front's read deadline, refused JG1599, and connections the product's gate ended at a deadline; a gate timeout is counted under the route its request head named, or under no route when it named none */
  readonly timeouts: number;
  /** the latest requests the percentiles are taken over, at most 1024 */
  readonly window: number;
}

export function routeRequestsOf(fields: Fields): RouteRequests {
  return {
    classes: fields.list("classes").map((each) => statusClassRequestsOf(each)),
    overLimit: fields.number("overLimit"),
    p50: fields.isNull("p50") ? null : fields.whole("p50"),
    p95: fields.isNull("p95") ? null : fields.whole("p95"),
    p99: fields.isNull("p99") ? null : fields.whole("p99"),
    requests: fields.number("requests"),
    route: fields.isNull("route") ? null : fields.text("route"),
    timeouts: fields.number("timeouts"),
    window: fields.number("window"),
  };
}

/** One of `walls` of `Telemetry`. */
export interface WallTelemetry {
  readonly clients: readonly ClientRequests[];
  /** requests of clients past the 64 names counted apart */
  readonly clientsBeyond: number;
  readonly keys: readonly KeyRequests[];
  readonly refusedProofs: readonly RefusedProofs[];
  readonly requests: readonly RequestRow[];
  readonly routes: readonly RouteRequests[];
  /** the wall the requests' proofs proved, or the wall a timed-out request's path names when the front holds it; null for the other requests no proof proved */
  readonly wall: string | null;
}

export function wallTelemetryOf(fields: Fields): WallTelemetry {
  return {
    clients: fields.list("clients").map((each) => clientRequestsOf(each)),
    clientsBeyond: fields.number("clientsBeyond"),
    keys: fields.list("keys").map((each) => keyRequestsOf(each)),
    refusedProofs: fields.list("refusedProofs").map((each) => refusedProofsOf(each)),
    requests: fields.list("requests").map((each) => requestRowOf(each)),
    routes: fields.list("routes").map((each) => routeRequestsOf(each)),
    wall: fields.isNull("wall") ? null : fields.text("wall"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/telemetry`, `GET /v1/platform/telemetry`. */
export interface Telemetry {
  /** the contract version the front answers */
  readonly contract: number;
  /** the front's time when it started counting, in microseconds: a front started again starts its counts empty and reads each wall's requests back from the database */
  readonly since: bigint;
  readonly walls: readonly WallTelemetry[];
}

export function telemetryOf(fields: Fields): Telemetry {
  return {
    contract: fields.number("contract"),
    since: fields.whole("since"),
    walls: fields.list("walls").map((each) => wallTelemetryOf(each)),
  };
}

/** The answer of `POST /v1/platform/organizations/{organization}/developers`. */
export interface DeveloperInvited {
  readonly developer: Id;
  readonly organization: Id;
  readonly membership: Id;
}

export function developerInvitedOf(fields: Fields): DeveloperInvited {
  return {
    developer: idOf(fields, "developer"),
    organization: idOf(fields, "organization"),
    membership: idOf(fields, "membership"),
  };
}

/** The answer of `POST /v1/platform/products/{product}/rename`. */
export interface ProductRenamed {
  readonly product: Id;
  /** the product's name */
  readonly name: string;
}

export function productRenamedOf(fields: Fields): ProductRenamed {
  return {
    product: idOf(fields, "product"),
    name: fields.text("name"),
  };
}

/** The answer of `POST /v1/platform/products/{product}/stop`, `POST /v1/platform/products/{product}/admin/stop`. */
export interface ProductStopped {
  readonly product: Id;
  /** the product's state: stopped */
  readonly state: string;
}

export function productStoppedOf(fields: Fields): ProductStopped {
  return {
    product: idOf(fields, "product"),
    state: fields.text("state"),
  };
}

/** The answer of `POST /v1/platform/products/{product}/restore`, `POST /v1/platform/products/{product}/admin/restore`. */
export interface ProductRestored {
  readonly product: Id;
  /** the product's state: active */
  readonly state: string;
  readonly keys: readonly IssuedKey[];
}

export function productRestoredOf(fields: Fields): ProductRestored {
  return {
    product: idOf(fields, "product"),
    state: fields.text("state"),
    keys: fields.list("keys").map((each) => issuedKeyOf(each)),
  };
}

/** The answer of `POST /v1/platform/products/{product}/admin/rollback`. */
export interface ProductRolledBack {
  readonly product: Id;
  /** how many kind moves were applied */
  readonly moved: number;
}

export function productRolledBackOf(fields: Fields): ProductRolledBack {
  return {
    product: idOf(fields, "product"),
    moved: fields.number("moved"),
  };
}

/** The answer of `POST /v1/platform/products/{product}/members/{member}/remove`. */
export interface MemberRemoved {
  readonly product: Id;
  readonly developer: Id;
  /** the member's state on the product: removed */
  readonly state: string;
}

export function memberRemovedOf(fields: Fields): MemberRemoved {
  return {
    product: idOf(fields, "product"),
    developer: idOf(fields, "developer"),
    state: fields.text("state"),
  };
}

/** One of `grants` of `AgentKeyList`. */
export interface AgentGrant {
  /** true while the agent is a member of the node; false once the grant was taken back */
  readonly held: boolean;
  readonly node: Id;
  /** the number of the operation the node grants: 1 start, 2 state, 3 retract, 4 join, 5 leave, 6 move, 7 declare, 8 end, 9 found, 10 begin key, 11 end key, 12 grant, 13 read, 14 erase */
  readonly operation: number;
}

export function agentGrantOf(fields: Fields): AgentGrant {
  return {
    held: fields.boolean("held"),
    node: idOf(fields, "node"),
    operation: fields.number("operation"),
  };
}

/** One of `keys` of `AgentKeyList`. */
export interface AgentKeyRow {
  /** microseconds since 1970 at which the key began */
  readonly began: bigint;
  /** the developer who ordered the key; null for a key begun before keys carried metadata */
  readonly developer: Id | null;
  /** microseconds since 1970 at which the key ended, left out while it stands */
  readonly ended: bigint | null;
  readonly key: Id;
  /** the key's actor name; null for a key begun before keys carried metadata */
  readonly name: string | null;
  /** why the key was made; null for a key begun before keys carried metadata */
  readonly reason: string | null;
  /** the key's role; null for a key begun before keys carried metadata */
  readonly role: string | null;
  /** the key's actor tag; null for a key begun before keys carried metadata */
  readonly tag: string | null;
}

export function agentKeyRowOf(fields: Fields): AgentKeyRow {
  return {
    began: fields.whole("began"),
    developer: fields.has("developer") ? idOf(fields, "developer") : null,
    ended: fields.has("ended") ? fields.whole("ended") : null,
    key: idOf(fields, "key"),
    name: fields.isNull("name") ? null : fields.text("name"),
    reason: fields.isNull("reason") ? null : fields.text("reason"),
    role: fields.isNull("role") ? null : fields.text("role"),
    tag: fields.isNull("tag") ? null : fields.text("tag"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/agents/{agent}/keys`. */
export interface AgentKeyList {
  readonly agent: Id;
  readonly grants: readonly AgentGrant[];
  readonly keys: readonly AgentKeyRow[];
}

export function agentKeyListOf(fields: Fields): AgentKeyList {
  return {
    agent: idOf(fields, "agent"),
    grants: fields.list("grants").map((each) => agentGrantOf(each)),
    keys: fields.list("keys").map((each) => agentKeyRowOf(each)),
  };
}

/** One of `nodes` of `UnitNodes`. */
export interface UnitNode {
  /** true when the unit is a member of the node now, its last row a join */
  readonly joined: boolean;
  /** the name of the kind the node is realized under */
  readonly kind: string;
  readonly node: Id;
  /** the row's place among the rows of the node and the unit, from 1 */
  readonly sequence: number;
  /** microseconds, the time of that row's transaction */
  readonly time: bigint;
  readonly transaction: Id;
  /** the version of that kind */
  readonly version: number;
}

export function unitNodeOf(fields: Fields): UnitNode {
  return {
    joined: fields.boolean("joined"),
    kind: fields.text("kind"),
    node: idOf(fields, "node"),
    sequence: fields.number("sequence"),
    time: fields.whole("time"),
    transaction: idOf(fields, "transaction"),
    version: fields.number("version"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/units/{unit}/nodes`. */
export interface UnitNodes {
  readonly unit: Id;
  readonly nodes: readonly UnitNode[];
  /** the node to send as `after` for the next page, empty on the last page */
  readonly next: string | null;
}

export function unitNodesOf(fields: Fields): UnitNodes {
  return {
    unit: idOf(fields, "unit"),
    nodes: fields.list("nodes").map((each) => unitNodeOf(each)),
    next: cursorOf(fields, "next"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/grants`. */
export interface GrantList {
  readonly wall: Id;
  readonly grants: readonly HeldGrant[];
  /** the grant to send as `after` for the next page, empty on the last page */
  readonly next: string | null;
}

export function grantListOf(fields: Fields): GrantList {
  return {
    wall: idOf(fields, "wall"),
    grants: fields.list("grants").map((each) => heldGrantOf(each)),
    next: cursorOf(fields, "next"),
  };
}

/** One of `dependsOn` of `KindVersion`. */
export interface KindDependence {
  /** how it is named: link (the unit a link joins), link_node (the node that joins them), member (a kind its members may be), rule (a rule over its members reads that kind alone), parameter (a unit parameter's kind), start or join (a step makes one), follows (a trigger follows its units) or calls (a trigger calls it) */
  readonly by: readonly string[];
  /** the name of the kind named */
  readonly kind: string;
}

export function kindDependenceOf(fields: Fields): KindDependence {
  return {
    by: fields.texts("by"),
    kind: fields.text("kind"),
  };
}

/** One of `versions` of `KindVersions`. */
export interface KindVersion {
  readonly declared: HeldKind;
  readonly dependsOn: readonly KindDependence[];
  /** null from a front of an older contract, which does not name it */
  readonly update: KindUpdate | null;
}

export function kindVersionOf(fields: Fields): KindVersion {
  return {
    declared: heldKindOf(fields.object("declared")),
    dependsOn: fields.list("dependsOn").map((each) => kindDependenceOf(each)),
    update: fields.has("update") ? kindUpdateOf(fields.object("update")) : null,
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/kinds/{kind}/versions`. */
export interface KindVersions {
  readonly wall: Id;
  /** the kind's name */
  readonly kind: string;
  readonly versions: readonly KindVersion[];
  /** the name of a kind in force on the wall that names this kind */
  readonly dependents: readonly string[];
  /** the version to send as `after` for the next page, empty on the last page */
  readonly next: string | null;
}

export function kindVersionsOf(fields: Fields): KindVersions {
  return {
    wall: idOf(fields, "wall"),
    kind: fields.text("kind"),
    versions: fields.list("versions").map((each) => kindVersionOf(each)),
    dependents: fields.texts("dependents"),
    next: cursorOf(fields, "next"),
  };
}

/** One of `agents` of `EnvironmentOperations`. */
export interface AgentOperations {
  /** how many of the agent's acts were accepted */
  readonly accepted: number;
  readonly agent: Id;
  /** how many of the agent's acts were refused */
  readonly refused: number;
}

export function agentOperationsOf(fields: Fields): AgentOperations {
  return {
    accepted: fields.number("accepted"),
    agent: idOf(fields, "agent"),
    refused: fields.number("refused"),
  };
}

/** One of `environments` of `PlatformOperations`. */
export interface EnvironmentOperations {
  /** how many acts were accepted; 0 for a wall that was not read */
  readonly accepted: number;
  readonly agents: readonly AgentOperations[];
  /** how many more agents acted than the 100 listed, which are those with the most acts; their acts are in the totals */
  readonly agentsBeyond: number;
  readonly codes: readonly CodeCount[];
  /** project (the product's definitions), live or sandbox */
  readonly environment: string;
  readonly product: Id;
  /** how many acts were refused; 0 for a wall that was not read */
  readonly refused: number;
  /** the code the wall's open was refused with, so its acts are in no total; null for a wall that was read */
  readonly unread: string | null;
  readonly wall: Id;
}

export function environmentOperationsOf(fields: Fields): EnvironmentOperations {
  return {
    accepted: fields.number("accepted"),
    agents: fields.list("agents").map((each) => agentOperationsOf(each)),
    agentsBeyond: fields.number("agentsBeyond"),
    codes: fields.list("codes").map((each) => codeCountOf(each)),
    environment: fields.text("environment"),
    product: idOf(fields, "product"),
    refused: fields.number("refused"),
    unread: fields.isNull("unread") ? null : fields.text("unread"),
    wall: idOf(fields, "wall"),
  };
}

/** One of `products` of `PlatformOperations`. */
export interface ProductOperations {
  /** how many acts were accepted */
  readonly accepted: number;
  readonly product: Id;
  /** how many acts were refused */
  readonly refused: number;
}

export function productOperationsOf(fields: Fields): ProductOperations {
  return {
    accepted: fields.number("accepted"),
    product: idOf(fields, "product"),
    refused: fields.number("refused"),
  };
}

/** The answer of `GET /v1/platform/operations`. */
export interface PlatformOperations {
  /** how many acts were accepted */
  readonly accepted: number;
  readonly codes: readonly CodeCount[];
  readonly environments: readonly EnvironmentOperations[];
  /** ISO 8601 UTC second the window starts at, included */
  readonly from: string;
  /** the wall to send as `after` for the next page, with the same from and to, empty on the last page */
  readonly next: string | null;
  readonly products: readonly ProductOperations[];
  /** how many acts were refused */
  readonly refused: number;
  /** ISO 8601 UTC second the window ends at, included */
  readonly to: string;
  /** how many acts were made: accepted and refused together */
  readonly total: number;
}

export function platformOperationsOf(fields: Fields): PlatformOperations {
  return {
    accepted: fields.number("accepted"),
    codes: fields.list("codes").map((each) => codeCountOf(each)),
    environments: fields.list("environments").map((each) => environmentOperationsOf(each)),
    from: fields.text("from"),
    next: cursorOf(fields, "next"),
    products: fields.list("products").map((each) => productOperationsOf(each)),
    refused: fields.number("refused"),
    to: fields.text("to"),
    total: fields.number("total"),
  };
}

/** One of `issuers` of `TokenKeySettings`. */
export interface TokenIssuer {
  /** the client id the issuer's ID tokens must name in aud */
  readonly audience: string;
  /** the https address of the issuer's OpenID Connect discovery document */
  readonly discovery: string;
  /** the issuer's iss, exactly as its ID tokens name it */
  readonly issuer: string;
}

export function tokenIssuerOf(fields: Fields): TokenIssuer {
  return {
    audience: fields.text("audience"),
    discovery: fields.text("discovery"),
    issuer: fields.text("issuer"),
  };
}

/** The `settings` of `TokenKey`. */
export interface TokenKeySettings {
  readonly issuerFact: Id;
  readonly issuers: readonly TokenIssuer[];
  /** the name of the agent kind in force on the wall that a user is started under */
  readonly kind: string;
  /** another grant node of the wall a user who signs in for the first time joins */
  readonly moreRoles: readonly Id[];
  /** an origin a sign-in may come from: scheme, host and port, as a browser sends Origin */
  readonly origins: readonly string[];
  readonly role: Id;
  readonly subjectFact: Id;
  /** the sensitive fact of the kind that keeps the ID token of each device's sign-in */
  readonly tokenFact: Id | null;
}

export function tokenKeySettingsOf(fields: Fields): TokenKeySettings {
  return {
    issuerFact: idOf(fields, "issuerFact"),
    issuers: fields.list("issuers").map((each) => tokenIssuerOf(each)),
    kind: fields.text("kind"),
    moreRoles: idsOf(fields, "moreRoles"),
    origins: fields.texts("origins"),
    role: idOf(fields, "role"),
    subjectFact: idOf(fields, "subjectFact"),
    tokenFact: fields.has("tokenFact") ? idOf(fields, "tokenFact") : null,
  };
}

/** The answer of `POST /v1/products/{product}/walls/{wall}/token-keys`, `POST /v1/products/{product}/walls/{wall}/token-keys/{publishable}/settings`. */
export interface TokenKey {
  readonly agent: Id;
  readonly key: Id;
  readonly origin: Id;
  /** the 32 public bytes of the front's Ed25519 key for this token key */
  readonly public: Uint8Array;
  readonly publishable: Id;
  readonly settings: TokenKeySettings;
  /** true while the front's key is begun on the wall and not ended, so users can sign in */
  readonly standing: boolean;
}

export function tokenKeyOf(fields: Fields): TokenKey {
  return {
    agent: idOf(fields, "agent"),
    key: idOf(fields, "key"),
    origin: idOf(fields, "origin"),
    public: sizedOf(fields, "public", KEY_BYTES),
    publishable: idOf(fields, "publishable"),
    settings: tokenKeySettingsOf(fields.object("settings")),
    standing: fields.boolean("standing"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/token-keys`. */
export interface TokenKeys {
  readonly wall: Id;
  readonly keys: readonly TokenKey[];
}

export function tokenKeysOf(fields: Fields): TokenKeys {
  return {
    wall: idOf(fields, "wall"),
    keys: fields.list("keys").map((each) => tokenKeyOf(each)),
  };
}

/** One of `lines` of `Statement`. */
export interface StatementLine {
  /** the line's amount in minor units, signed */
  readonly amount: bigint;
  /** the holding's balance after the line, in minor units */
  readonly balance: bigint;
  /** the line's place in its transaction, from 1 */
  readonly line: number;
  /** microseconds, the time of the act */
  readonly time: bigint;
  readonly transaction: Id;
}

export function statementLineOf(fields: Fields): StatementLine {
  return {
    amount: fields.whole("amount"),
    balance: fields.whole("balance"),
    line: fields.number("line"),
    time: fields.whole("time"),
    transaction: idOf(fields, "transaction"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/units/{unit}/statement`. */
export interface Statement {
  /** ISO 8601 UTC time the period starts, held */
  readonly from: string;
  readonly lines: readonly StatementLine[];
  readonly measure: Id;
  /** ISO 8601 UTC time the period ends, held */
  readonly to: string;
  readonly unit: Id;
}

export function statementOf(fields: Fields): Statement {
  return {
    from: fields.text("from"),
    lines: fields.list("lines").map((each) => statementLineOf(each)),
    measure: idOf(fields, "measure"),
    to: fields.text("to"),
    unit: idOf(fields, "unit"),
  };
}

/** One of `facts` of `UnitAt`. */
export interface UnitAtFact {
  readonly attribute: Id;
  /** the fact's name as the declaring act stated it; null when none was stated */
  readonly name: string | null;
  /** the value as the unit encodes it; a sensitive value is the sealed bytes its row holds */
  readonly value: Uint8Array;
  /** the number of the value's type */
  readonly valueType: number;
}

export function unitAtFactOf(fields: Fields): UnitAtFact {
  return {
    attribute: idOf(fields, "attribute"),
    name: fields.isNull("name") ? null : fields.text("name"),
    value: bytesOf(fields, "value"),
    valueType: fields.number("valueType"),
  };
}

/** One of `holdings` of `UnitAt`. */
export interface NetHolding {
  readonly measure: Id;
  /** the sum of the holding's lines, in minor units */
  readonly net: bigint;
}

export function netHoldingOf(fields: Fields): NetHolding {
  return {
    measure: idOf(fields, "measure"),
    net: fields.whole("net"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/units/{unit}/as-of`. */
export interface UnitAt {
  /** ISO 8601 UTC time asked */
  readonly at: string;
  readonly facts: readonly UnitAtFact[];
  readonly holdings: readonly NetHolding[];
  /** true when a version of the unit was made at or before the time */
  readonly stood: boolean;
  /** the transaction that made that version; null when none */
  readonly transaction: string | null;
  readonly unit: Id;
  /** the last version made at or before the time; null when none */
  readonly version: number | null;
}

export function unitAtOf(fields: Fields): UnitAt {
  return {
    at: fields.text("at"),
    facts: fields.list("facts").map((each) => unitAtFactOf(each)),
    holdings: fields.list("holdings").map((each) => netHoldingOf(each)),
    stood: fields.boolean("stood"),
    transaction: fields.isNull("transaction") ? null : fields.text("transaction"),
    unit: idOf(fields, "unit"),
    version: fields.isNull("version") ? null : fields.number("version"),
  };
}

/** The answer of `GET /v1/products/{product}/walls/{wall}/units/{unit}/dated`. */
export interface UnitDated {
  /** microseconds, the business date the version states; null when none */
  readonly businessDate: bigint | null;
  /** ISO 8601 UTC time asked */
  readonly date: string;
  readonly facts: readonly UnitAtFact[];
  readonly head: SignedHead | null;
  readonly holdings: readonly NetHolding[];
  readonly proof: LeafProof | null;
  readonly sealing: SignedHead | null;
  /** true when a version stood dated by then */
  readonly stood: boolean;
  /** the transaction that made that version; null when none */
  readonly transaction: string | null;
  readonly unit: Id;
  /** the version in force at the date; null when none */
  readonly version: number | null;
}

export function unitDatedOf(fields: Fields): UnitDated {
  return {
    businessDate: fields.isNull("businessDate") ? null : fields.whole("businessDate"),
    date: fields.text("date"),
    facts: fields.list("facts").map((each) => unitAtFactOf(each)),
    head: fields.has("head") ? signedHeadOf(fields.object("head")) : null,
    holdings: fields.list("holdings").map((each) => netHoldingOf(each)),
    proof: fields.has("proof") ? leafProofOf(fields.object("proof")) : null,
    sealing: fields.has("sealing") ? signedHeadOf(fields.object("sealing")) : null,
    stood: fields.boolean("stood"),
    transaction: fields.isNull("transaction") ? null : fields.text("transaction"),
    unit: idOf(fields, "unit"),
    version: fields.isNull("version") ? null : fields.number("version"),
  };
}

/** The answer of `POST /v1/products/{product}/walls/{wall}/sign-in`. */
export interface SignInAnswer {
  readonly wall: Id;
  readonly agent: Id;
  readonly origin: Id;
  readonly key: Id;
}

export function signInAnswerOf(fields: Fields): SignInAnswer {
  return {
    wall: idOf(fields, "wall"),
    agent: idOf(fields, "agent"),
    origin: idOf(fields, "origin"),
    key: idOf(fields, "key"),
  };
}

/** The answer of `POST /v1/products/{product}/walls/{wall}/effects/reserve`, `POST /v1/products/{product}/walls/{wall}/effects/confirm`, `POST /v1/products/{product}/walls/{wall}/effects/release`, `POST /v1/products/{product}/walls/{wall}/effects/reconcile`. */
export interface EffectAnswerBody {
  /** the stable operation key text */
  readonly key: string;
  /** the effect state: reserved, applied, unknown, reconciled or declined; null before a reserve */
  readonly state: "reserved" | "applied" | "unknown" | "reconciled" | "declined" | null;
  /** the single-use applied permit issued by confirm, when one was issued */
  readonly permit: Id | null;
  /** true when the applied permit was consumed */
  readonly permitConsumed: boolean;
  /** the outbox state: pending, claimed, delivered, unknown, reconciled or declined; null before an enqueue */
  readonly outboxState: "pending" | "claimed" | "delivered" | "unknown" | "reconciled" | "declined" | null;
  /** the agent that holds the outbox claim, when one stands */
  readonly outboxOwner: Id | null;
  /** microseconds, when the outbox claim ends, when one stands */
  readonly outboxClaimedUntil: bigint | null;
  /** microseconds, the writer's time of the act */
  readonly at: bigint;
}

export function effectAnswerBodyOf(fields: Fields): EffectAnswerBody {
  return {
    key: fields.text("key"),
    state: fields.isNull("state") ? null : wordOf(fields, "state", ["reserved", "applied", "unknown", "reconciled", "declined"] as const),
    permit: fields.has("permit") ? idOf(fields, "permit") : null,
    permitConsumed: fields.boolean("permitConsumed"),
    outboxState: fields.isNull("outboxState") ? null : wordOf(fields, "outboxState", ["pending", "claimed", "delivered", "unknown", "reconciled", "declined"] as const),
    outboxOwner: fields.has("outboxOwner") ? idOf(fields, "outboxOwner") : null,
    outboxClaimedUntil: fields.has("outboxClaimedUntil") ? fields.whole("outboxClaimedUntil") : null,
    at: fields.whole("at"),
  };
}
