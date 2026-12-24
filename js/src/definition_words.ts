// Made by crates/contract/src/sdk_words.rs from the types that read the definitions file: never edited by hand.
// Written again by the program sdk-codes (crates/contract/src/bin/sdk_codes.rs), run at the repository's root.

/** The atoms a kind is of. */
export const ATOM_WORDS = ["entity", "agent", "membership", "operation", "transaction", "trigger"] as const;

export type AtomWord = (typeof ATOM_WORDS)[number];

/** Whether a primitive act may change a kind's units. */
export const ACCESS_WORDS = ["open", "closed"] as const;

export type AccessWord = (typeof ACCESS_WORDS)[number];

/** The types of a fact. */
export const FACT_TYPE_WORDS = ["time", "amount", "yes_no", "text", "bytes", "number", "decimal"] as const;

export type FactTypeWord = (typeof FACT_TYPE_WORDS)[number];

/** The classes of characters a text admits. */
export const CLASS_WORDS = ["digit", "letter", "space", "punctuation", "line_break", "tab", "symbol", "mark", "unicode_punctuation"] as const;

export type ClassWord = (typeof CLASS_WORDS)[number];

/** The operators of a rule. */
export const OPERATOR_WORDS = ["equal", "not_equal", "less_than", "less_than_or_equal", "greater_than", "greater_than_or_equal", "between", "overlaps", "disjoint", "contains", "adjacent", "implies"] as const;

export type OperatorWord = (typeof OPERATOR_WORDS)[number];

/** The types of a value a rule states. */
export const RULE_VALUE_TYPE_WORDS = ["time", "amount", "yes_no", "text", "number", "decimal"] as const;

export type RuleValueTypeWord = (typeof RULE_VALUE_TYPE_WORDS)[number];

/** What a transaction kind's transactions may do. */
export const EFFECT_WORDS = ["value", "fact", "membership"] as const;

export type EffectWord = (typeof EFFECT_WORDS)[number];

/** The grants an operation kind may need. */
export const GRANT_WORDS = ["start", "state", "retract", "join", "leave"] as const;

export type GrantWord = (typeof GRANT_WORDS)[number];

/** Whether two members may share more than one node. */
export const PAIRS_WORDS = ["any", "once"] as const;

export type PairsWord = (typeof PAIRS_WORDS)[number];

/** Whether two nodes may hold the same members. */
export const DUPLICATES_WORDS = ["allowed", "refused"] as const;

export type DuplicatesWord = (typeof DUPLICATES_WORDS)[number];

/** Where a trigger comes from. */
export const ORIGIN_WORDS = ["signed", "scheduled", "reacting"] as const;

export type OriginWord = (typeof ORIGIN_WORDS)[number];

/** The number each fact type has. */
export const FACT_TYPE_NUMBER: { readonly [word in FactTypeWord]: bigint } = {
  time: 1n,
  amount: 2n,
  yes_no: 3n,
  text: 4n,
  bytes: 5n,
  number: 6n,
  decimal: 7n,
};

/** The number each access has. */
export const ACCESS_NUMBER: { readonly [word in AccessWord]: bigint } = {
  open: 1n,
  closed: 2n,
};

/** The number each operator has. */
export const OPERATOR_NUMBER: { readonly [word in OperatorWord]: bigint } = {
  equal: 1n,
  not_equal: 2n,
  less_than: 3n,
  less_than_or_equal: 4n,
  greater_than: 5n,
  greater_than_or_equal: 6n,
  between: 7n,
  overlaps: 8n,
  disjoint: 9n,
  contains: 10n,
  adjacent: 11n,
  implies: 13n,
};

/** The number each effect has. */
export const EFFECT_NUMBER: { readonly [word in EffectWord]: bigint } = {
  value: 1n,
  fact: 2n,
  membership: 3n,
};

/** The names of the parts each fact type's limits take. */
export interface LimitParts {
  readonly time: "earliest" | "latest";
  readonly amount: "least" | "most";
  readonly yes_no: "low" | "high";
  readonly text: "shortest" | "longest" | "format" | "choices";
  readonly bytes: "shortest" | "longest";
  readonly number: "least" | "most";
  readonly decimal: "scale" | "least" | "most";
}

/** The class of a kind, each by its number. */
export enum KindClass {
  Entity = 1,
  Agent = 5,
  Membership = 2,
  Operation = 3,
  Transaction = 4,
  Trigger = 6,
}

/** A class of characters a text format admits, each by its bit. */
export enum TextClass {
  Digit = 1,
  Letter = 2,
  Space = 4,
  Punctuation = 8,
  LineBreak = 16,
  Tab = 32,
  Symbol = 64,
  Mark = 128,
  UnicodePunctuation = 256,
}

/** The class each word names. */
export const CLASS_OF_WORD: { readonly [word in ClassWord]: TextClass } = {
  digit: TextClass.Digit,
  letter: TextClass.Letter,
  space: TextClass.Space,
  punctuation: TextClass.Punctuation,
  line_break: TextClass.LineBreak,
  tab: TextClass.Tab,
  symbol: TextClass.Symbol,
  mark: TextClass.Mark,
  unicode_punctuation: TextClass.UnicodePunctuation,
};
