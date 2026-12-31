// Where a developer's secret key signs (ADR 0005 section 5; crates/front/src/keys.rs `PlaceAnswer`): the secret holds the key, the project wall
// and the origin; the front answers the rest on `GET /v1/keys/{key}/place`: the key's name and environment, and the first agent of the project
// wall and of the environment's wall (left out until that wall is founded). The answer (answers.ts `PlaceAnswer`) is held to the secret it
// was asked for: an answer for another key, origin or project wall is refused, never used.

import { PlaceAnswer, placeAnswerOf } from "./answers.js";
import type { Target } from "./bodies.js";
import { Fields } from "./json.js";
import { Id, idBytes } from "./id.js";
import { toHex } from "./octets.js";
import { SecretKey } from "./secretkey.js";

/** Where the key signs, as the front answers it, held to the secret that asked (`keyPlaceOf`). */
export type KeyPlace = PlaceAnswer;

/** The front's place answer is not for the key that asked: the field named is another than the secret's. */
export class PlaceNotOfTheKey extends Error {
  constructor(readonly field: string) {
    super(`the front's place answer is not for this secret key: its ${field} is not the key's`);
    this.name = "PlaceNotOfTheKey";
  }
}

/** The key's environment has no wall founded yet, so no act or read of its data can be signed. */
export class EnvironmentWallNotFounded extends Error {
  constructor(readonly environment: Target) {
    super(`the ${environment} environment's wall is not founded yet: the key cannot sign for it`);
    this.name = "EnvironmentWallNotFounded";
  }
}

const LETTERS = "0123456789abcdefghijklmnopqrstuv";
const NAME_LETTERS = 24;

/** The name of key `key` of `environment`: the environment's prefix and 24 base32 letters of the id's last 120 bits (`Environment::key_name`). */
export function keyNameOf(environment: Target, key: Id): string {
  return prefixOf(environment) + lettersOf(key);
}

/** The prefix the current front gives a key of `environment` (`Environment::key_prefix`). */
function prefixOf(environment: Target): string {
  return environment === "sandbox" ? "sreg_key_test_" : "sreg_key_prod_";
}

/** The older prefixes a key's stored name can still carry: `jk_key_` for keys made before 2026-12-14, and `sreg_key_live_` for production keys made before 2026-12-17. */
function olderPrefixesOf(environment: Target): readonly string[] {
  return environment === "sandbox" ? ["jk_key_test_"] : ["sreg_key_live_", "jk_key_live_"];
}

function lettersOf(key: Id): string {
  const bits = BigInt(`0x${toHex(idBytes(key))}`);
  let letters = "";
  for (let letter = NAME_LETTERS - 1; letter >= 0; letter -= 1) {
    letters += LETTERS.charAt(Number((bits >> BigInt(letter * 5)) & 31n));
  }
  return letters;
}

/** Every name key `key` of `environment` can be stored under: the current prefix and each older prefix. */
export function keyNamesOf(environment: Target, key: Id): readonly string[] {
  const letters = lettersOf(key);
  return [prefixOf(environment) + letters, ...olderPrefixesOf(environment).map((prefix) => prefix + letters)];
}

/** The place the front's answer `fields` shows for `secret`'s key, held to the secret. */
export function keyPlaceOf(fields: Fields, secret: SecretKey): KeyPlace {
  const place = placeAnswerOf(fields);
  if (place.key !== secret.id) {
    throw new PlaceNotOfTheKey("key");
  }
  if (place.origin !== secret.origin) {
    throw new PlaceNotOfTheKey("origin");
  }
  if (place.project.wall !== secret.wall) {
    throw new PlaceNotOfTheKey("project wall");
  }
  if (!keyNamesOf(place.environment, place.key).includes(place.keyName)) {
    throw new PlaceNotOfTheKey("name");
  }
  return place;
}
