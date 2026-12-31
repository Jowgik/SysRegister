// The wire of the developer layer (contract version 10; crates/front/src/route.rs, deploy.rs, byname.rs): the routes that take a project's
// definitions to an environment and write and read units by kind and fact names, and the hashes their proofs sign. These routes are
// listed with the rest of the front's routes (wire.ts `routes`), in the front's order, and their bodies with the rest (bodies.ts).

import type { Target } from "./bodies.js";
import { Id } from "./id.js";
import { Domain, field, leaf } from "./leaf.js";
import { READ_TAG } from "./tags.js";
import { CONTRACT_VERSION } from "./wire.js";

/** The version of the routes' contract the developer layer is written against: the SDK's one version (wire.ts `CONTRACT_VERSION`). */
export const DEVELOPER_CONTRACT_VERSION = CONTRACT_VERSION;

/** What a read of the developer layer asks, each by its own number in the read's hash (`Asked`, numbered on from `Declaring` = 9; `Place` is the read of where a key signs). */
export enum DeveloperAsked {
  Deploy = 10,
  Written = 11,
  Looked = 12,
  Place = 13,
  Query = 14,
}

/** The hash the proof of a deploy signs for `wall` (the project or the wall moved): the read tag, what is asked and the environment (`Deploy::asked`). */
export function deployHash(wall: Id, target: Target): Uint8Array {
  return leaf(Domain.Command, [field.text(READ_TAG), field.int(BigInt(DeveloperAsked.Deploy)), field.id(wall), field.text(target)]);
}

/** The hash the proof of an act body written with names signs: the wall and the body's exact text (`Asked::Written.named`). */
export function writtenHash(wall: Id, text: string): Uint8Array {
  return leaf(Domain.Command, [field.text(READ_TAG), field.int(BigInt(DeveloperAsked.Written)), field.id(wall), field.text(text)]);
}

/** The hash the proof of a read of a unit by fact names signs: the unit and the names in the order asked (`Asked::Looked.listing`). */
export function lookedHash(unit: Id, names: readonly string[]): Uint8Array {
  return leaf(Domain.Command, [field.text(READ_TAG), field.int(BigInt(DeveloperAsked.Looked)), field.id(unit), ...names.map((name) => field.text(name))]);
}

/** The hash the proof of the read of where a key signs: the key's id (`Asked::Place.hash`). */
export function placeHash(key: Id): Uint8Array {
  return leaf(Domain.Command, [field.text(READ_TAG), field.int(BigInt(DeveloperAsked.Place)), field.id(key)]);
}
