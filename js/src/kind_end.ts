// The end of a kind on a wall (design.md 4.7; crates/engine/src/kind_rules/ending): a kind the definitions no longer hold is deprecated for
// three months, a window the developer lengthens or shortens, and retired at its end. Each step is one act of the wall that states, under
// attributes the engine fixes, which step it is, the kind's name and, for a moved end, the end. This is the one home of those attributes and
// of the facts such an act states, in the order of `KindEnd::facts`.

import type { KindEnd } from "./answers.js";
import { CARRIED } from "./carried.js";
import { ActFactAsk, value } from "./fact.js";
import { parseId } from "./id.js";
import { MICROS_PER_MILLI } from "./limits.js";

/** The attributes of a step of a kind's end, each a fixed id the engine declares on every wall (ending/attributes.rs). */
export const ENDING = {
  step: parseId("01950000-0000-7000-8000-000000000108"),
  kind: parseId("01950000-0000-7000-8000-000000000109"),
  ends: parseId("01950000-0000-7000-8000-00000000010a"),
} as const;

/** Which step of a kind's end an act takes (`EndStep`): the kind is deprecated, ends at another time, in microseconds since 1970, or is in force again. */
export type EndStep = { readonly case: "deprecated" } | { readonly case: "ends_at"; readonly at: bigint } | { readonly case: "kept" };

/** The facts the act states, in the order the engine writes them (`KindEnd::facts`). */
export function endFacts(kind: string, step: EndStep): ActFactAsk[] {
  const stated = (number: bigint): ActFactAsk[] => [
    { attribute: ENDING.step, value: value.number(number) },
    { attribute: ENDING.kind, value: value.text(kind) },
  ];
  switch (step.case) {
    case "deprecated":
      return stated(1n);
    case "ends_at":
      return [...stated(2n), { attribute: ENDING.ends, value: value.time(step.at) }];
    case "kept":
      return stated(3n);
  }
}

/** Whether the facts an act's action states change the wall's kinds, by the version they carry or the step of a kind's end they take: such an act is the operation Declare (`Content::carries_kind`). */
export function changesKinds(facts: readonly { readonly attribute: string }[]): boolean {
  return facts.some((each) => each.attribute === CARRIED.act || each.attribute === ENDING.step);
}

/** The end a deploy gives a deprecated kind, by the kind's name: a `Date`, or microseconds since 1970 as a bigint, as `KindEnd.ends` holds them. */
export type KindEndsAsked = { readonly [kind: string]: Date | bigint };

/** The `Date` given as a kind's end holds no time. */
export class KindEndNotATime extends Error {
  constructor(readonly kind: string) {
    super(`the end given for the kind ${kind} is not a time: give a valid Date, or microseconds since 1970 as a bigint`);
    this.name = "KindEndNotATime";
  }
}

/** One kind and the end asked for it, in microseconds since 1970. */
export interface AskedEnd {
  readonly kind: string;
  readonly at: bigint;
}

/** Every end asked, in microseconds. */
export function askedEnds(asked: KindEndsAsked): readonly AskedEnd[] {
  return Object.entries(asked).map(([kind, at]) => {
    if (typeof at === "bigint") {
      return { kind, at };
    }
    const millis = at.getTime();
    if (Number.isNaN(millis)) {
      throw new KindEndNotATime(kind);
    }
    return { kind, at: BigInt(millis) * MICROS_PER_MILLI };
  });
}

/** The ends of `asked` the wall does not hold yet, beside those its answer shows (`ending`): a deploy signs one act for each. */
export function endsToMove(asked: readonly AskedEnd[], ending: readonly KindEnd[]): readonly AskedEnd[] {
  return asked.filter((each) => !ending.some((held) => held.kind === each.kind && held.ends === each.at));
}

/** The day and time a kind retires, or retired, as a `Date`, to the millisecond. */
export function endDate(end: KindEnd): Date {
  return new Date(Number(end.ends / MICROS_PER_MILLI));
}
