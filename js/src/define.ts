// Definitions written in the developer's language (ADR 0005 section 5; founder, 2026-11-25: "JSON wire, SDKs generated from the contract, typed
// app clients generated from each developer's kinds"; 2026-11-27: "a developer develops app using his language ... defines the tables and link
// with BE. need change in tables? one migration. done."). A kind is a value of this file: its facts are typed, and the one JSON text the front's
// parser reads (crates/front/src/definitions.rs) is made from them, byte for byte the same text for the same kinds (and the same text the Python
// SDK makes, sdk/python/src/jowgik/define.py). The typed client over these kinds is typed.ts.
//
//   const Note = kind("Note", {
//     atom: "entity",
//     access: "open",
//     state: { fact: "status", first: "draft", steps: [["draft", "published"]] },
//     facts: { status: text({ required: true, longest: 20, only: ["draft", "published"] }), price: amount({ least: 0, most: 100000000 }) },
//   });
//   const definitions = defineKinds([Note]);
//   await db.deploy(definitions.text, "sandbox", "the first release");
//
// What the types hold: a fact name the kind does not have, a value of another type than the fact's, a required fact left out, a state that
// is not a text fact of the kind, a first state or a step the state fact's `only` does not list. What stays for the front: a fact's name
// malformed, a name two kinds give different limits, and every limit the engine's declaration unit refuses (the front's refusal, with its line).

import { AccessWord, CLASS_WORDS, ClassWord, DuplicatesWord, EffectWord, FactTypeWord, GrantWord, LimitParts, OperatorWord, PairsWord } from "./definition_words.js";
import type { Direction } from "./shelf.js";
import type { ComparisonWord } from "./words.js";

/** A whole number a limit takes: a JavaScript number that is a whole number below 2^53, or a bigint. */
export type Whole = number | bigint;

/** A limit that cannot be written as the whole number the file holds. */
export class LimitNotWritable extends Error {
  constructor(readonly field: string, why: string) {
    super(`the limit ${field} cannot be written: ${why}`);
    this.name = "LimitNotWritable";
  }
}

/** The types of a fact, as the file writes them. */
export type FactType = FactTypeWord;

/** A class of characters a text admits. */
export type TextWord = ClassWord;

/** The classes a text takes when its format is not given: the four the engine named first, so a definition written before the later classes keeps its bytes. */
const DEFAULT_FORMAT: readonly TextWord[] = ["digit", "letter", "space", "punctuation"];

/** The value of a fact as a call carries it. */
export type Given = Whole | string | boolean | Uint8Array;

/** What a fact of every type states about itself. */
export interface Common<R extends boolean> {
  /** A start must state the fact (true), or may leave it out (false, the default). */
  readonly required?: R;
  /** The fact is personal data (default false). */
  readonly sensitive?: boolean;
  /** The fact is unique among its kind's units by this comparison; absent, it is not unique. */
  readonly unique?: ComparisonWord;
}

function whole(field: string, given: Whole): string {
  if (typeof given === "bigint") {
    return given.toString();
  }
  if (!Number.isSafeInteger(given)) {
    throw new LimitNotWritable(field, "a number is a whole number below 2^53; give a bigint for a larger one");
  }
  return String(given);
}

/** What every fact is to a kind: its type, whether a start must state it, whether it is personal data, and its text in the file. */
export interface AnyFact {
  /** Types only: the value a start gives; never set, never read. */
  readonly value: Given;
  readonly type: FactType;
  readonly required: boolean;
  readonly sensitive: boolean;
  /** The fact `name` as the file writes it. */
  json(name: string): string;
}

/**
 * One fact: its type name `T`, the value `V` a start gives for it, and whether it is required `R`. `value` and `needs` exist only for the types:
 * they are never set and never read.
 */
export class Fact<T extends FactType, V extends Given, R extends boolean> implements AnyFact {
  declare readonly value: V;
  declare readonly needs: R;

  constructor(
    readonly type: T,
    readonly required: boolean,
    readonly sensitive: boolean,
    readonly unique: ComparisonWord | null,
    private readonly limits: (fact: string) => string,
  ) {}

  json(name: string): string {
    const unique = this.unique === null ? "" : `,"unique":${JSON.stringify(this.unique)}`;
    return `{"name":${JSON.stringify(name)},"sensitive":${this.sensitive},"required":${this.required},"limits":${this.limits(name)}${unique}}`;
  }
}

function needed(common: Common<boolean>): boolean {
  return common.required === undefined ? false : common.required;
}

function personal(common: Common<boolean>): boolean {
  return common.sensitive === undefined ? false : common.sensitive;
}

function uniqueness(common: Common<boolean>): ComparisonWord | null {
  return common.unique === undefined ? null : common.unique;
}

/** The limits of a fact type as the file writes them: the type, then every part the type takes and no other, in the order given. */
function written<T extends FactTypeWord>(type: T, parts: { readonly [part in LimitParts[T]]: string }): string {
  const each = Object.entries<string>(parts).map(([part, value]) => `"${part}":${value}`);
  return `{"type":"${type}",${each.join(",")}}`;
}

function or(given: Whole | undefined, otherwise: Whole): Whole {
  return given === undefined ? otherwise : given;
}

/** A time, in microseconds since 1970, between `earliest` and `latest`. A start gives a bigint or a number. */
export function time<const R extends boolean = false>(options: Common<R> & { readonly earliest: Whole; readonly latest: Whole }): Fact<"time", Whole, R> {
  return new Fact("time", needed(options), personal(options), uniqueness(options), (name) => written("time", { earliest: whole(`${name}.earliest`, options.earliest), latest: whole(`${name}.latest`, options.latest) }));
}

/** An amount in minor units (cents, paisa), between `least` and `most`. */
export function amount<const R extends boolean = false>(options: Common<R> & { readonly least: Whole; readonly most: Whole }): Fact<"amount", Whole, R> {
  return new Fact("amount", needed(options), personal(options), uniqueness(options), (name) => written("amount", { least: whole(`${name}.least`, options.least), most: whole(`${name}.most`, options.most) }));
}

/** The first and the last of the span over no (0) and yes (1) that `allowed` names. */
function spanOf(allowed: "yes" | "no" | "either"): { readonly low: string; readonly high: string } {
  switch (allowed) {
    case "no":
      return { low: "0", high: "0" };
    case "yes":
      return { low: "1", high: "1" };
    case "either":
      return { low: "0", high: "1" };
  }
}

/** A yes or no: `allowed` says which a start may state (default either). */
export function yesNo<const R extends boolean = false>(options: Common<R> & { readonly allowed?: "yes" | "no" | "either" } = {}): Fact<"yes_no", boolean, R> {
  const allowed = options.allowed === undefined ? "either" : options.allowed;
  return new Fact("yes_no", needed(options), personal(options), uniqueness(options), () => written("yes_no", spanOf(allowed)));
}

/**
 * A text of `shortest` (default 0) to `longest` characters of the classes `format` (default digit, letter, space and punctuation), any value or, with `only`, one of
 * the values listed; a start then gives exactly those values.
 */
export function text<const O extends readonly string[] = readonly string[], const R extends boolean = false>(
  options: Common<R> & { readonly shortest?: Whole; readonly longest: Whole; readonly format?: readonly TextWord[]; readonly only?: O },
): Fact<"text", O[number], R> {
  return new Fact("text", needed(options), personal(options), uniqueness(options), (name) => {
    const given = options.format === undefined ? DEFAULT_FORMAT : options.format;
    // The classes' own order, so the same limits are the same bytes whatever order they were given in.
    const format = CLASS_WORDS.filter((word) => given.includes(word));
    const choices = options.only === undefined ? '"any"' : `{"only":${JSON.stringify(options.only)}}`;
    return written("text", {
      shortest: whole(`${name}.shortest`, or(options.shortest, 0)),
      longest: whole(`${name}.longest`, options.longest),
      format: JSON.stringify(format),
      choices,
    });
  });
}

/** Bytes of `shortest` (default 0) to `longest` bytes. */
export function bytes<const R extends boolean = false>(options: Common<R> & { readonly shortest?: Whole; readonly longest: Whole }): Fact<"bytes", Uint8Array, R> {
  return new Fact("bytes", needed(options), personal(options), uniqueness(options), (name) => written("bytes", { shortest: whole(`${name}.shortest`, or(options.shortest, 0)), longest: whole(`${name}.longest`, options.longest) }));
}

/** A whole number between `least` and `most`. */
export function number<const R extends boolean = false>(options: Common<R> & { readonly least: Whole; readonly most: Whole }): Fact<"number", Whole, R> {
  return new Fact("number", needed(options), personal(options), uniqueness(options), (name) => written("number", { least: whole(`${name}.least`, options.least), most: whole(`${name}.most`, options.most) }));
}

/** A decimal of `scale` digits after the point, between `least` and `most` whole units at that scale (1.50 at scale 2 is 150). A start gives its text, such as "12.50". */
export function decimal<const R extends boolean = false>(
  options: Common<R> & { readonly scale: Whole; readonly least: Whole; readonly most: Whole },
): Fact<"decimal", string, R> {
  return new Fact(
    "decimal",
    needed(options),
    personal(options),
    uniqueness(options),
    (name) => written("decimal", { scale: whole(`${name}.scale`, options.scale), least: whole(`${name}.least`, options.least), most: whole(`${name}.most`, options.most) }),
  );
}

/** The fact builders under one name, as the package exports them (`time`, `amount` and `decimal` are the by-name values' names already): `fact.text(...)`. */
export const fact = { time, amount, yesNo, text, bytes, number, decimal } as const;

/** A kind's facts by name. */
export type Facts = { readonly [name: string]: AnyFact };

/** The value a start gives for a fact. */
export type ValueOf<A extends AnyFact> = A["value"];

/** The names of the facts of `F` that are text, the one type a state is held in. */
export type TextKeys<F extends Facts> = { [K in keyof F & string]: F[K] extends { readonly type: "text" } ? K : never }[keyof F & string];

/** The atoms `kind` builds (entity and agent): the rest have their own builders here. */
export type Atom = "entity" | "agent";

/** Whether a primitive act may change a kind's units (open), or only an operation may (closed). */
export type Access = AccessWord;

/** The value sides and measures an entity kind declares. */
export interface ValueSpec {
  readonly owe: boolean;
  readonly hold: boolean;
  readonly measures: readonly string[];
}

/** A stated value of a rule, as the file writes it. */
export type RuleValue =
  | { readonly type: "time"; readonly value: Whole }
  | { readonly type: "amount"; readonly value: Whole }
  | { readonly type: "yes_no"; readonly value: boolean }
  | { readonly type: "text"; readonly value: string }
  | { readonly type: "number"; readonly value: Whole }
  | { readonly type: "decimal"; readonly value: string };

/** One side of a rule, as the file writes it. */
export type RuleOperand =
  | { readonly fact: string }
  | { readonly present: string }
  | { readonly stated: string }
  | { readonly agent_of_earlier: string }
  | { readonly span: { readonly start: string; readonly end: string } }
  | { readonly holding: string }
  | "identity"
  | "act_time"
  | "act_agent"
  | { readonly value: RuleValue }
  | { readonly bounds: { readonly low: RuleValue; readonly high: RuleValue } }
  | { readonly check: Rule };

/** An operator of a rule, from the engine's closed set. */
export type RuleOperator = OperatorWord;

/** One rule of an entity or agent kind: its left operand, its operator and its right operand. */
export interface Rule {
  readonly left: RuleOperand;
  readonly operator: RuleOperator;
  readonly right: RuleOperand;
}

function ruleValueJson(value: RuleValue): string {
  switch (value.type) {
    case "time":
      return `{"type":"time","value":${whole("rule.value", value.value)}}`;
    case "amount":
      return `{"type":"amount","value":${whole("rule.value", value.value)}}`;
    case "yes_no":
      return `{"type":"yes_no","value":${value.value}}`;
    case "text":
      return `{"type":"text","value":${JSON.stringify(value.value)}}`;
    case "number":
      return `{"type":"number","value":${whole("rule.value", value.value)}}`;
    case "decimal":
      return `{"type":"decimal","value":${JSON.stringify(value.value)}}`;
  }
}

function ruleOperandJson(operand: RuleOperand): string {
  if (operand === "identity" || operand === "act_time" || operand === "act_agent") {
    return JSON.stringify(operand);
  }
  if ("fact" in operand) return `{"fact":${JSON.stringify(operand.fact)}}`;
  if ("present" in operand) return `{"present":${JSON.stringify(operand.present)}}`;
  if ("stated" in operand) return `{"stated":${JSON.stringify(operand.stated)}}`;
  if ("agent_of_earlier" in operand) return `{"agent_of_earlier":${JSON.stringify(operand.agent_of_earlier)}}`;
  if ("span" in operand) return `{"span":{"start":${JSON.stringify(operand.span.start)},"end":${JSON.stringify(operand.span.end)}}}`;
  if ("holding" in operand) return `{"holding":${JSON.stringify(operand.holding)}}`;
  if ("value" in operand) return `{"value":${ruleValueJson(operand.value)}}`;
  if ("bounds" in operand) return `{"bounds":{"low":${ruleValueJson(operand.bounds.low)},"high":${ruleValueJson(operand.bounds.high)}}}`;
  return `{"check":${ruleJson(operand.check)}}`;
}

function ruleJson(rule: Rule): string {
  return `{"left":${ruleOperandJson(rule.left)},"operator":${JSON.stringify(rule.operator)},"right":${ruleOperandJson(rule.right)}}`;
}

function valueJson(value: ValueSpec): string {
  return `{"owe":${value.owe},"hold":${value.hold},"measures":${JSON.stringify(value.measures)}}`;
}

/** What a developer writes for an entity or agent kind. */
export interface KindSpec<F extends Facts, K extends string> {
  readonly atom: Atom;
  readonly access: Access;
  /** The state: the text fact that holds it, the state a unit starts in, and the steps (from, to) a unit may take. */
  readonly state: {
    readonly fact: K & TextKeys<F>;
    readonly first: ValueOf<F[K]>;
    readonly steps: readonly (readonly [ValueOf<F[K]>, ValueOf<F[K]>])[];
  };
  readonly facts: F;
  /** What an entity kind's units hold: their sides and measures; absent, the kind declares none. */
  readonly value?: ValueSpec;
  /** The rules an entity or agent kind's units keep. */
  readonly rules?: readonly Rule[];
}

/** A kind: its name, its facts typed, and the JSON the front reads. */
export class Kind<N extends string, F extends Facts> {
  constructor(
    readonly name: N,
    readonly atom: Atom,
    readonly access: Access,
    readonly stateFact: string,
    readonly first: string,
    readonly steps: readonly (readonly [string, string])[],
    readonly facts: F,
    readonly value: ValueSpec | null = null,
    readonly rules: readonly Rule[] = [],
  ) {}

  /** The kind as the file writes it, in the file's order of parts. */
  json(): string {
    const steps = this.steps.map(([from, to]) => `{"from":${JSON.stringify(from)},"to":${JSON.stringify(to)}}`).join(",");
    const facts = Object.entries(this.facts)
      .map(([name, fact]) => fact.json(name))
      .join(",");
    const value = this.value === null ? "" : `,"value":${valueJson(this.value)}`;
    const rules = this.rules.length === 0 ? "" : `,"rules":[${this.rules.map(ruleJson).join(",")}]`;
    return `{"name":${JSON.stringify(this.name)},"atom":"${this.atom}","access":"${this.access}","state":${JSON.stringify(this.stateFact)},"first":${JSON.stringify(this.first)},"steps":[${steps}],"facts":[${facts}]${value}${rules}}`;
  }
}

/** The kind `name` with the facts and the state `spec` gives. */
export function kind<const N extends string, F extends Facts, const K extends string>(name: N, spec: KindSpec<F, K>): Kind<N, F> {
  const steps = spec.state.steps.map(([from, to]) => [String(from), String(to)] as const);
  return new Kind(name, spec.atom, spec.access, spec.state.fact, String(spec.state.first), steps, spec.facts, spec.value === undefined ? null : spec.value, spec.rules === undefined ? [] : spec.rules);
}

/** How many, on one side of one pair of states, as the file writes it. */
export type CountWord =
  | { readonly type: "any" }
  | { readonly type: "at_least"; readonly n: Whole }
  | { readonly type: "at_most"; readonly n: Whole }
  | { readonly type: "between"; readonly low: Whole; readonly high: Whole };

function countJson(count: CountWord): string {
  switch (count.type) {
    case "any":
      return '{"type":"any"}';
    case "at_least":
      return `{"type":"at_least","n":${whole("count.n", count.n)}}`;
    case "at_most":
      return `{"type":"at_most","n":${whole("count.n", count.n)}}`;
    case "between":
      return `{"type":"between","low":${whole("count.low", count.low)},"high":${whole("count.high", count.high)}}`;
  }
}

/** The rule for one pair of a node state and a member state. */
export interface MembershipCount {
  readonly node_state: string;
  readonly member_state: string;
  readonly per_node: CountWord;
  readonly per_member: CountWord;
}

/** What a membership kind's file part declares: its states, member kinds, count rules per pair and pair rules. */
export interface MembershipRules {
  readonly node_states: readonly string[];
  readonly member_states: readonly string[];
  readonly member_kinds: readonly string[];
  readonly counts: readonly MembershipCount[];
  readonly pairs: PairsWord;
  readonly duplicates: DuplicatesWord;
  readonly direction: Direction;
}

/** What a developer writes for a membership kind. */
export interface MembershipSpec<F extends Facts, K extends string> {
  readonly access: Access;
  readonly state: {
    readonly fact: K & TextKeys<F>;
    readonly first: ValueOf<F[K]>;
    readonly steps: readonly (readonly [ValueOf<F[K]>, ValueOf<F[K]>])[];
  };
  readonly facts: F;
  readonly membership: MembershipRules;
}

/** The direction as the front's parser reads it: `"flat"`, or `{"nested":"<the inner node's kind>"}`. */
function directionJson(direction: Direction): string {
  return direction === "flat" ? `"flat"` : `{"nested":${JSON.stringify(direction.nested)}}`;
}

function membershipJson(rules: MembershipRules): string {
  const counts = rules.counts
    .map(
      (each) =>
        `{"node_state":${JSON.stringify(each.node_state)},"member_state":${JSON.stringify(each.member_state)},"per_node":${countJson(each.per_node)},"per_member":${countJson(each.per_member)}}`,
    )
    .join(",");
  return `{"node_states":${JSON.stringify(rules.node_states)},"member_states":${JSON.stringify(rules.member_states)},"member_kinds":${JSON.stringify(rules.member_kinds)},"counts":[${counts}],"pairs":"${rules.pairs}","duplicates":"${rules.duplicates}","direction":${directionJson(rules.direction)}}`;
}

/** A membership kind: its name, its node facts and the JSON the front reads. */
export class MembershipKind<N extends string, F extends Facts> {
  constructor(
    readonly name: N,
    readonly access: Access,
    readonly stateFact: string,
    readonly first: string,
    readonly steps: readonly (readonly [string, string])[],
    readonly facts: F,
    readonly membership: MembershipRules,
  ) {}

  json(): string {
    const steps = this.steps.map(([from, to]) => `{"from":${JSON.stringify(from)},"to":${JSON.stringify(to)}}`).join(",");
    const facts = Object.entries(this.facts)
      .map(([name, fact]) => fact.json(name))
      .join(",");
    return `{"name":${JSON.stringify(this.name)},"atom":"membership","access":"${this.access}","state":${JSON.stringify(this.stateFact)},"first":${JSON.stringify(this.first)},"steps":[${steps}],"facts":[${facts}],"membership":${membershipJson(this.membership)}}`;
  }
}

/** The membership kind `name` with the node facts, state and membership rules `spec` gives. */
export function membershipKind<const N extends string, F extends Facts, const K extends string>(name: N, spec: MembershipSpec<F, K>): MembershipKind<N, F> {
  const steps = spec.state.steps.map(([from, to]) => [String(from), String(to)] as const);
  return new MembershipKind(name, spec.access, spec.state.fact, String(spec.state.first), steps, spec.facts, spec.membership);
}

/** The grant word an operation kind requires: one of the unit primitives its steps call. */
export type OperationGrant = GrantWord;

/** A parameter's type: a fact type by its word, or an existing unit of a kind. */
export type OperationParameterType = FactType | { readonly unit: string };

/** One parameter of an operation kind. */
export interface OperationParameter {
  readonly name: string;
  readonly type: OperationParameterType;
}

/** A fact a step states and the parameter that gives its value. */
export interface OperationBind {
  readonly fact: string;
  readonly parameter: string;
}

/** One step of an operation kind's expansion. */
export type OperationStep =
  | { readonly start: { readonly unit: string; readonly kind: string; readonly facts: readonly OperationBind[] } }
  | { readonly join: { readonly kind: string; readonly first: string; readonly others: readonly string[]; readonly facts: readonly OperationBind[] } }
  | {
      readonly join_named: {
        readonly node: string;
        readonly kind: string;
        readonly first: string;
        readonly others: readonly string[];
        readonly facts: readonly OperationBind[];
      };
    }
  | { readonly state: { readonly unit: string; readonly facts: readonly OperationBind[] } }
  | { readonly retract: { readonly unit: string; readonly facts: readonly OperationBind[] } }
  | { readonly leave: { readonly unit: string; readonly node: string } }
  | { readonly transfer: { readonly from: string; readonly to: string; readonly currency: string; readonly amount: string } };

/** One attribute an operation kind's steps may state. */
export interface OperationAttribute {
  readonly name: string;
  readonly sensitive: boolean;
}

/** What a developer writes for an operation kind. */
export interface OperationSpec {
  readonly access: Access;
  readonly grant: OperationGrant;
  readonly parameters: readonly OperationParameter[];
  readonly steps: readonly OperationStep[];
  readonly attributes: readonly OperationAttribute[];
}

function bindsJson(binds: readonly OperationBind[]): string {
  return binds.map((each) => `{"fact":${JSON.stringify(each.fact)},"parameter":${JSON.stringify(each.parameter)}}`).join(",");
}

function parameterJson(parameter: OperationParameter): string {
  const type = typeof parameter.type === "string" ? JSON.stringify(parameter.type) : `{"unit":${JSON.stringify(parameter.type.unit)}}`;
  return `{"name":${JSON.stringify(parameter.name)},"type":${type}}`;
}

function stepJson(step: OperationStep): string {
  if ("start" in step) {
    return `{"start":{"unit":${JSON.stringify(step.start.unit)},"kind":${JSON.stringify(step.start.kind)},"facts":[${bindsJson(step.start.facts)}]}}`;
  }
  if ("join" in step) {
    return `{"join":{"kind":${JSON.stringify(step.join.kind)},"first":${JSON.stringify(step.join.first)},"others":${JSON.stringify(step.join.others)},"facts":[${bindsJson(step.join.facts)}]}}`;
  }
  if ("join_named" in step) {
    return `{"join_named":{"node":${JSON.stringify(step.join_named.node)},"kind":${JSON.stringify(step.join_named.kind)},"first":${JSON.stringify(step.join_named.first)},"others":${JSON.stringify(step.join_named.others)},"facts":[${bindsJson(step.join_named.facts)}]}}`;
  }
  if ("state" in step) {
    return `{"state":{"unit":${JSON.stringify(step.state.unit)},"facts":[${bindsJson(step.state.facts)}]}}`;
  }
  if ("retract" in step) {
    return `{"retract":{"unit":${JSON.stringify(step.retract.unit)},"facts":[${bindsJson(step.retract.facts)}]}}`;
  }
  if ("leave" in step) {
    return `{"leave":{"unit":${JSON.stringify(step.leave.unit)},"node":${JSON.stringify(step.leave.node)}}}`;
  }
  return `{"transfer":{"from":${JSON.stringify(step.transfer.from)},"to":${JSON.stringify(step.transfer.to)},"currency":${JSON.stringify(step.transfer.currency)},"amount":${JSON.stringify(step.transfer.amount)}}}`;
}

/** An operation kind: its name, its parameters, grant, steps and attributes, as the front reads them. */
export class OperationKind<N extends string> {
  constructor(
    readonly name: N,
    readonly access: Access,
    readonly grant: OperationGrant,
    readonly parameters: readonly OperationParameter[],
    readonly steps: readonly OperationStep[],
    readonly attributes: readonly OperationAttribute[],
  ) {}

  json(): string {
    const parameters = this.parameters.map(parameterJson).join(",");
    const steps = this.steps.map(stepJson).join(",");
    const attributes = this.attributes.map((each) => `{"name":${JSON.stringify(each.name)},"sensitive":${each.sensitive}}`).join(",");
    return `{"name":${JSON.stringify(this.name)},"atom":"operation","access":"${this.access}","state":"","first":"","steps":[],"facts":[],"operation":{"name":${JSON.stringify(this.name)},"grant":"${this.grant}","parameters":[${parameters}],"steps":[${steps}],"attributes":[${attributes}]}}`;
  }
}

/** The operation kind `name` with its access, grant, parameters, steps and attributes. */
export function operationKind<const N extends string>(name: N, spec: OperationSpec): OperationKind<N> {
  return new OperationKind(name, spec.access, spec.grant, spec.parameters, spec.steps, spec.attributes);
}

/** When a unit of a scheduled trigger kind is due. */
export type TriggerDue =
  | { readonly type: "period"; readonly first: Whole; readonly period: Whole }
  | { readonly type: "fact"; readonly name: string };

/** One parameter of the called operation and the fact of the followed kind that supplies it. */
export interface TriggerSource {
  readonly parameter: string;
  readonly fact: string;
}

/** What each firing of a caused trigger calls. */
export interface TriggerCall {
  readonly operation: string;
  readonly target: string;
  readonly stated: string;
  readonly sources: readonly TriggerSource[];
}

/** Where a trigger kind's triggers come from. */
export type TriggerOrigin =
  | { readonly type: "signed" }
  | { readonly type: "scheduled"; readonly follows: string; readonly due: TriggerDue; readonly calls: TriggerCall }
  | { readonly type: "reacting"; readonly follows: string; readonly calls: TriggerCall };

/** One fact a trigger kind lists, by the name the project declares and whether it is personal data. */
export interface TriggerFact {
  readonly name: string;
  readonly sensitive: boolean;
}

/** What a developer writes for a trigger kind. */
export interface TriggerSpec {
  readonly origin: TriggerOrigin;
  readonly facts: readonly TriggerFact[];
}

function dueJson(due: TriggerDue): string {
  if (due.type === "fact") return `{"type":"fact","name":${JSON.stringify(due.name)}}`;
  return `{"type":"period","first":${whole("trigger.due.first", due.first)},"period":${whole("trigger.due.period", due.period)}}`;
}

function callJson(call: TriggerCall): string {
  const sources = call.sources.map((each) => `{"parameter":${JSON.stringify(each.parameter)},"fact":${JSON.stringify(each.fact)}}`).join(",");
  return `{"operation":${JSON.stringify(call.operation)},"target":${JSON.stringify(call.target)},"stated":${JSON.stringify(call.stated)},"sources":[${sources}]}`;
}

function originJson(origin: TriggerOrigin): string {
  switch (origin.type) {
    case "signed":
      return '{"type":"signed"}';
    case "scheduled":
      return `{"type":"scheduled","follows":${JSON.stringify(origin.follows)},"due":${dueJson(origin.due)},"calls":${callJson(origin.calls)}}`;
    case "reacting":
      return `{"type":"reacting","follows":${JSON.stringify(origin.follows)},"calls":${callJson(origin.calls)}}`;
  }
}

/** A trigger kind: its origin, the call it makes and the facts its triggers state. */
export class TriggerKind<N extends string> {
  constructor(readonly name: N, readonly origin: TriggerOrigin, readonly triggerFacts: readonly TriggerFact[]) {}

  json(): string {
    const facts = this.triggerFacts.map((each) => `{"name":${JSON.stringify(each.name)},"sensitive":${each.sensitive}}`).join(",");
    return `{"name":${JSON.stringify(this.name)},"atom":"trigger","access":"closed","state":"","first":"","steps":[],"facts":[],"trigger":{"name":${JSON.stringify(this.name)},"origin":${originJson(this.origin)},"facts":[${facts}]}}`;
  }
}

/** The trigger kind `name` with the origin and facts `spec` gives. */
export function triggerKind<const N extends string>(name: N, spec: TriggerSpec): TriggerKind<N> {
  return new TriggerKind(name, spec.origin, spec.facts);
}

/** What a transaction kind's transactions may do. */
export type { EffectWord };

/** What a developer writes for a transaction kind. */
export interface TransactionSpec<F extends Facts, K extends string> {
  readonly access: Access;
  readonly state: {
    readonly fact: K & TextKeys<F>;
    readonly first: ValueOf<F[K]>;
    readonly steps: readonly (readonly [ValueOf<F[K]>, ValueOf<F[K]>])[];
  };
  readonly facts: F;
  readonly effects: readonly EffectWord[];
}

/** A transaction kind: its name, its facts typed, its effects and the JSON the front reads. */
export class TransactionKind<N extends string, F extends Facts> {
  constructor(
    readonly name: N,
    readonly access: Access,
    readonly stateFact: string,
    readonly first: string,
    readonly steps: readonly (readonly [string, string])[],
    readonly facts: F,
    readonly effects: readonly EffectWord[],
  ) {}

  json(): string {
    const steps = this.steps.map(([from, to]) => `{"from":${JSON.stringify(from)},"to":${JSON.stringify(to)}}`).join(",");
    const facts = Object.entries(this.facts)
      .map(([name, fact]) => fact.json(name))
      .join(",");
    return `{"name":${JSON.stringify(this.name)},"atom":"transaction","access":"${this.access}","state":${JSON.stringify(this.stateFact)},"first":${JSON.stringify(this.first)},"steps":[${steps}],"facts":[${facts}],"effects":${JSON.stringify(this.effects)}}`;
  }
}

/** The transaction kind `name` with the facts, state and effects `spec` gives. */
export function transactionKind<const N extends string, F extends Facts, const K extends string>(name: N, spec: TransactionSpec<F, K>): TransactionKind<N, F> {
  const steps = spec.state.steps.map(([from, to]) => [String(from), String(to)] as const);
  return new TransactionKind(name, spec.access, spec.state.fact, String(spec.state.first), steps, spec.facts, spec.effects);
}

/** A kind of any atom and facts. */
export type AnyKind = Kind<string, Facts> | MembershipKind<string, Facts> | OperationKind<string> | TriggerKind<string> | TransactionKind<string, Facts>;

/** The kinds of a project, with the one text of them the front reads. */
export class Definitions<Ks extends readonly AnyKind[]> {
  constructor(readonly kinds: Ks) {}

  /** The definitions file's text: the same kinds always make the same bytes. */
  get text(): string {
    return `{"kinds":[${this.kinds.map((each) => each.json()).join(",")}]}`;
  }
}

/** The definitions of the kinds, in the order given. */
export function defineKinds<const Ks extends readonly AnyKind[]>(kinds: Ks): Definitions<Ks> {
  return new Definitions(kinds);
}
