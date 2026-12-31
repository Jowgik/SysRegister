// How one field of an answer is read, each way once: the decoders of answers.ts, made from docs/contract.json, call these and `Fields`
// alone. A field that is absent, of another type or malformed is a `WireError` naming it. Internal: index.ts does not export it.

import { checkedCode } from "./errors.js";
import { decodeValue, FactValue, Stance, stanceOf, ValueMalformed } from "./fact.js";
import { Id, IdMalformed, parseId } from "./id.js";
import { Fields, WireError } from "./json.js";
import { Base64Malformed, fromBase64 } from "./octets.js";
import { SecretKey, SecretKeyUnreadable, ShownOnce } from "./secretkey.js";

function idIn(where: string, name: string, text: string): Id {
  try {
    return parseId(text);
  } catch (failure) {
    if (failure instanceof IdMalformed) {
      throw new WireError(where, `field ${name} is not an id: ${failure.message}`);
    }
    throw failure;
  }
}

function bytesIn(where: string, name: string, text: string): Uint8Array {
  try {
    return fromBase64(text);
  } catch (failure) {
    if (failure instanceof Base64Malformed) {
      throw new WireError(where, `field ${name} is not base64: ${failure.message}`);
    }
    throw failure;
  }
}

/** The id the field `name` holds. */
export function idOf(fields: Fields, name: string): Id {
  return idIn(fields.where, name, fields.text(name));
}

/** The ids the list `name` holds. */
export function idsOf(fields: Fields, name: string): Id[] {
  return fields.texts(name).map((each) => idIn(fields.where, name, each));
}

/** The bytes the field `name` holds as base64, of any length. */
export function bytesOf(fields: Fields, name: string): Uint8Array {
  return bytesIn(fields.where, name, fields.text(name));
}

/** Bytes of exactly `length` that the field `name` holds as base64. */
export function sizedOf(fields: Fields, name: string, length: number): Uint8Array {
  const bytes = bytesOf(fields, name);
  if (bytes.length !== length) {
    throw new WireError(fields.where, `field ${name} is ${bytes.length} bytes, not ${length}`);
  }
  return bytes;
}

/** The byte strings, each of exactly `length`, that the list `name` holds as base64: the sibling hashes of a proof's path. */
export function siblingsOf(fields: Fields, name: string, length: number): Uint8Array[] {
  return fields.texts(name).map((each) => {
    const bytes = bytesIn(fields.where, name, each);
    if (bytes.length !== length) {
      throw new WireError(fields.where, `a sibling of ${name} is ${bytes.length} bytes, not ${length}`);
    }
    return bytes;
  });
}

function noneOf(words: readonly string[]): string {
  const last = words[words.length - 1];
  switch (words.length) {
    case 1:
      return `is not ${last}`;
    case 2:
      return `is neither ${words[0]} nor ${last}`;
    default:
      return `is none of ${words.slice(0, -1).join(", ")} or ${last}`;
  }
}

/** The field `name` when it is one of `words`. */
export function wordOf<T extends string>(fields: Fields, name: string, words: readonly T[]): T {
  const text = fields.text(name);
  const found = words.find((each) => each === text);
  if (found === undefined) {
    throw new WireError(fields.where, `${name} ${JSON.stringify(text)} ${noneOf(words)}`);
  }
  return found;
}

/** The refusal's code the field `name` holds: `JG` and digits. */
export function codeOf(fields: Fields, name: string): string {
  return checkedCode(fields.text(name), fields.where);
}

/** The secret key the field `name` holds; the error names the part that is wrong and never the text. */
export function secretOf(fields: Fields, name: string): SecretKey {
  try {
    return SecretKey.parse(fields.text(name));
  } catch (failure) {
    if (failure instanceof SecretKeyUnreadable) {
      throw new WireError(fields.where, `field ${name}: ${failure.message}`);
    }
    throw failure;
  }
}

/** The key's text the field `name` holds, to be taken once by the caller who saves it. */
export function shownOnceOf(fields: Fields, name: string): ShownOnce {
  return new ShownOnce(fields.text(name));
}

/** The cursor of the next page, or null on the last page, which the front answers as empty text. */
export function cursorOf(fields: Fields, name: string): string | null {
  const cursor = fields.text(name);
  return cursor === "" ? null : cursor;
}

/** The fact's value the field `name` holds as the unit encodes it, of the type whose number the field `type` holds. */
export function factOf(fields: Fields, type: string, name: string): FactValue {
  try {
    return decodeValue(fields.number(type), bytesOf(fields, name));
  } catch (failure) {
    if (failure instanceof ValueMalformed) {
      throw new WireError(fields.where, `field ${name}: ${failure.message}`);
    }
    throw failure;
  }
}

/** The stance whose number the field `name` holds. */
export function stanceIn(fields: Fields, name: string): Stance {
  try {
    return stanceOf(fields.number(name));
  } catch (failure) {
    if (failure instanceof ValueMalformed) {
      throw new WireError(fields.where, `field ${name}: ${failure.message}`);
    }
    throw failure;
  }
}
