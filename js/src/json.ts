// Outside JSON enters through one reader (the SDK's side of core-rules.md bar 11): a text is parsed into `Json`, and every field a
// route's answer must hold is read by name, a missing or mistyped field being a `WireError` naming it: no default stands for an
// absent field.

import { ExactJsonUnreadable, Held, parseHeld } from "./exactjson.js";

export type Json = null | boolean | number | string | Json[] | { [key: string]: Json };

/** The front's answer is not shaped as its contract says: the field named is absent or of another type. */
export class WireError extends Error {
  constructor(readonly where: string, readonly why: string) {
    super(`${where}: ${why}`);
    this.name = "WireError";
  }
}

/** The JSON a text holds. */
export function parseJson(text: string): Json {
  try {
    return JSON.parse(text);
  } catch (failure) {
    throw new WireError("the reply", `not JSON (${failure instanceof Error ? failure.message : "unreadable"}): ${JSON.stringify(text.slice(0, 200))}`);
  }
}

/** The JSON an answer's text holds, no whole number rounded; a text that is not JSON is a `WireError`. */
export function parseAnswer(text: string): Held {
  try {
    return parseHeld(text);
  } catch (failure) {
    if (failure instanceof ExactJsonUnreadable) {
      throw new WireError("the reply", `not JSON (${failure.why} at character ${failure.at}): ${JSON.stringify(text.slice(0, 200))}`);
    }
    throw failure;
  }
}

function isHeldList(value: Held): value is readonly Held[] {
  return Array.isArray(value);
}

/** The value as `JSON.parse` gives it: a whole number beyond 2^53 is the nearest JavaScript number. */
function jsonOf(value: Held): Json {
  if (typeof value === "bigint") {
    return Number(value);
  }
  if (value === null || typeof value !== "object") {
    return value;
  }
  if (isHeldList(value)) {
    return value.map(jsonOf);
  }
  return Object.fromEntries(Object.entries(value).map(([name, each]) => [name, jsonOf(each)]));
}

/** A JSON object whose fields are read by name. */
export class Fields {
  readonly #object: { readonly [key: string]: Held };

  constructor(readonly where: string, json: Held) {
    if (json === null || typeof json !== "object" || isHeldList(json)) {
      throw new WireError(where, "not a JSON object");
    }
    this.#object = json;
  }

  has(name: string): boolean {
    return Object.hasOwn(this.#object, name);
  }

  /** The object as JSON. */
  toJson(): Json {
    return jsonOf(this.#object);
  }

  /** The names of the fields held. */
  names(): string[] {
    return Object.keys(this.#object);
  }

  #get(name: string): Held {
    const found = Object.hasOwn(this.#object, name) ? this.#object[name] : undefined;
    if (found === undefined) {
      throw new WireError(this.where, `no field ${name}`);
    }
    return found;
  }

  text(name: string): string {
    const found = this.#get(name);
    if (typeof found !== "string") {
      throw new WireError(this.where, `field ${name} is not text`);
    }
    return found;
  }

  /** A whole number; one beyond 2^53 is the nearest JavaScript number, and `whole` reads it exactly. */
  number(name: string): number {
    const found = this.#get(name);
    if (typeof found === "bigint") {
      return Number(found);
    }
    if (typeof found !== "number" || !Number.isInteger(found)) {
      throw new WireError(this.where, `field ${name} is not a whole number`);
    }
    return found;
  }

  /** A whole number of 64 bits, exactly as the answer wrote it. */
  whole(name: string): bigint {
    const nearest = this.number(name);
    const found = this.#get(name);
    return typeof found === "bigint" ? found : BigInt(nearest);
  }

  boolean(name: string): boolean {
    const found = this.#get(name);
    if (typeof found !== "boolean") {
      throw new WireError(this.where, `field ${name} is not a yes or no`);
    }
    return found;
  }

  object(name: string): Fields {
    return new Fields(`${this.where}.${name}`, this.#get(name));
  }

  list(name: string): Fields[] {
    const found = this.#get(name);
    if (!isHeldList(found)) {
      throw new WireError(this.where, `field ${name} is not a list`);
    }
    return found.map((each, at) => new Fields(`${this.where}.${name}[${at}]`, each));
  }

  /** A list of texts: each element is text. */
  texts(name: string): string[] {
    const found = this.#get(name);
    if (!isHeldList(found)) {
      throw new WireError(this.where, `field ${name} is not a list`);
    }
    return found.map((each, at) => {
      if (typeof each !== "string") {
        throw new WireError(`${this.where}.${name}[${at}]`, "not text");
      }
      return each;
    });
  }

  /** The field is JSON null: how a route's answer states an absence, as `code` of an applied outcome. */
  isNull(name: string): boolean {
    return this.#get(name) === null;
  }

  /** A field the server always sends, null when there is none: null, or the value as `read` reads it. A field left out is a `WireError`. */
  nullable<T>(name: string, read: (fields: Fields, name: string) => T): T | null {
    return this.isNull(name) ? null : read(this, name);
  }

  /** A field the server leaves out when there is none: null, or the value as `read` reads it. A field stated as null is read by `read`. */
  optional<T>(name: string, read: (fields: Fields, name: string) => T): T | null {
    return this.has(name) ? read(this, name) : null;
  }
}
