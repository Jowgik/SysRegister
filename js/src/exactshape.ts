// What a value read by `parseExact` is, told once, so a reader narrows it to the declared type and casts nothing; and the exact JSON text of a
// value, the other way. Internal: index.ts does not export it.

import { Exact } from "./exactjson.js";

/** The members of a JSON object read exactly. */
export interface ExactMembers {
  readonly [name: string]: Exact;
}

export function isExactList(value: Exact): value is readonly Exact[] {
  return Array.isArray(value);
}

export function isExactObject(value: Exact): value is ExactMembers {
  return value !== null && typeof value === "object" && !isExactList(value);
}

/** Why `exactWhole` has none for a number: the words each caller's own error gives. */
export const NUMBER_NOT_EXACT = "a number is a whole number below 2^53; give a bigint for a larger one";

/** The whole number a developer gave, or null when a JavaScript number does not hold one exactly. */
export function exactWhole(given: number | bigint): bigint | null {
  return typeof given === "number" && !Number.isSafeInteger(given) ? null : BigInt(given);
}

/** JSON text of a value with whole numbers beyond 2^53 written exactly: a `bigint` is its digits. */
export function printExact(value: null | boolean | number | bigint | string | object): string {
  if (typeof value === "bigint") {
    return value.toString();
  }
  if (value === null || typeof value !== "object") {
    return JSON.stringify(value);
  }
  if (Array.isArray(value)) {
    return `[${value.map((each) => printExact(each)).join(",")}]`;
  }
  return `{${Object.entries(value)
    .map(([name, each]) => `${JSON.stringify(name)}:${printExact(each)}`)
    .join(",")}}`;
}
