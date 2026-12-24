// The measure id of a currency name (crates/front/src/names.rs `Names::measure`; ADR 0005 section 5; design.md section 5, "a holding is per unit,
// per measure"): a currency is a measure. A developer writes a currency as `KRW` or `USD`; the engine holds a measure by its id. One name in one
// project is one id, made by the engine's one derivation of an id from what it holds (`base::id::derived`) over the project's wall and the name,
// under a seed of its own, so no measure's id is a fact's. Written here from that derivation, held equal to the front's by the vectors of
// crates/front/tests/def_transaction/definitions.rs and of this SDK's money tests.

import { everyCharacter, isCapital, isDigit } from "./ascii.js";
import { Id, idAt } from "./id.js";
import { Domain, field, leaf } from "./leaf.js";
import { NAME_LONGEST } from "./limits.js";
import { ID_RANDOM_BYTES } from "./sizes.js";

/** What the derivation is seeded with, so no fact's attribute is a measure's (`names.rs` `MEASURE_SEED`). */
const SEED = "measure name of a project";

/** A text that is no currency name: 1 to 64 characters, each a capital ASCII letter, a digit or an underscore, the first a letter. */
export class MeasureNameMalformed extends Error {
  constructor(readonly given: string) {
    super(`${JSON.stringify(given)} is not a currency name: 1 to ${NAME_LONGEST} characters of capital letters, digits and underscores, the first a letter`);
    this.name = "MeasureNameMalformed";
  }
}

/** Whether `name` is a currency name. */
export function isMeasureName(name: string): boolean {
  return name.length <= NAME_LONGEST && isCapital(name.charAt(0)) && everyCharacter(name, (char) => isCapital(char) || isDigit(char) || char === "_");
}

/** The measure id of the currency named `name` in the project whose wall is `project`: the same name always gives the same id. */
export function measureOf(project: Id, name: string): Id {
  if (!isMeasureName(name)) {
    throw new MeasureNameMalformed(name);
  }
  const seed = leaf(Domain.Action, [field.text(SEED), field.id(project), field.text(name)]);
  return idAt(0n, seed.subarray(0, ID_RANDOM_BYTES));
}
