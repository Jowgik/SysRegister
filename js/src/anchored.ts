// What the sealer signed (contract version 5): the message of a wall's signed head, the sealer's public key and the check of its signature.
// The answers that show a signed head and a kind's declaring act are in answers.ts, made from the contract.

import { ed25519 } from "@noble/curves/ed25519";
import { SregTransportError } from "./errors.js";
import { STATUS } from "./http.js";
import { Id, idBytes } from "./id.js";
import { WireError } from "./json.js";
import { concat, i64, utf8 } from "./octets.js";
import { KEY_BYTES } from "./sizes.js";

/** The context a sealed head's message starts with (crates/seal/src/head.rs `CONTEXT`). */
const HEAD_CONTEXT = "jowgik.sealed-head.1";

/** The message the sealer signs for the head `head` of `organization`'s commit `number`: the context, the organization's 16 bytes, the number as 8 big-endian bytes, the head (`Head::message`). */
export function headMessage(organization: Id, number: bigint, head: Uint8Array): Uint8Array {
  return concat([utf8(HEAD_CONTEXT), idBytes(organization), i64(number), head]);
}

/** The head store answered the read of a sealer's public key with another status than 200: no key is published under the name, or the store does not let it be read. */
export class SealerKeyUnread extends Error {
  constructor(readonly keyName: string, readonly status: number) {
    super(`the head store answered ${status} to the read of ${keyName}`);
    this.name = "SealerKeyUnread";
  }
}

/** The key name the sealer's public key of `organization` is published under in the head store, beside its heads (crates/sealer/src/publish.rs `name`). */
export function sealerKeyName(organization: Id): string {
  return `sealers/${organization}`;
}

/**
 * The sealer's public key of `organization`, read from the head store at `headStore`, the address its objects are read at (the head
 * store in the second account, outside the product's host; its operator gives the address). The key is the one the sealer wrote once
 * under `sealerKeyName`, and is what `headHolds` takes as `sealer`. A failed connection is a `SregTransportError`; an answer other
 * than 200 is a `SealerKeyUnread`; a body that is not 32 bytes of an Ed25519 point is a `WireError`.
 */
export async function readSealerKey(headStore: string, organization: Id): Promise<Uint8Array> {
  const name = sealerKeyName(organization);
  let reply: Response;
  try {
    reply = await fetch(`${headStore}/${name}`, { method: "GET" });
  } catch (failure) {
    throw new SregTransportError("GET", name, failure instanceof Error ? failure : new Error("the connection failed"));
  }
  if (reply.status !== STATUS.ok) {
    throw new SealerKeyUnread(name, reply.status);
  }
  const key = new Uint8Array(await reply.arrayBuffer());
  if (key.length !== KEY_BYTES) {
    throw new WireError(`GET ${name}`, `the key is ${key.length} bytes, not ${KEY_BYTES}`);
  }
  try {
    ed25519.Point.fromBytes(key, false);
  } catch {
    throw new WireError(`GET ${name}`, "the key is not a point of Ed25519");
  }
  return key;
}

/** Whether `signature` is the sealer's, under its public key `sealer`, over the head's message: strict Ed25519 as the seal checks it (`SignedHead::published`, `verify_strict`). */
export function headHolds(organization: Id, number: bigint, head: Uint8Array, signature: Uint8Array, sealer: Uint8Array): boolean {
  try {
    return ed25519.verify(signature, headMessage(organization, number, head), sealer, { zip215: false });
  } catch {
    return false;
  }
}
