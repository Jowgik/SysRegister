// An app user's sign-in through a token key (docs/defects.md row 128; design ADR 0005:71): the device makes its Ed25519 key, asks its
// identity provider for an ID token whose nonce is base64url(SHA-256(the 32 public bytes)), posts both to the wall's sign-in route and
// signs every later act with the device key. The secret never leaves the device.

import { sha256 } from "@noble/hashes/sha2";
import { Front } from "./client.js";
import { Signer } from "./claim.js";
import { Id, issueId } from "./id.js";
import { OriginKey } from "./key.js";
import { toBase64, toBase64Url } from "./octets.js";

/** The nonce an ID token must carry for the device key whose 32 public bytes are `publicBytes`: base64url(SHA-256(publicBytes)) without padding. */
export function deviceNonce(publicBytes: Uint8Array): string {
  return toBase64Url(sha256(publicBytes));
}

/** A new device key for an app user's sign-in. */
export async function newDeviceKey(): Promise<OriginKey> {
  return OriginKey.generate();
}

/** An app user signed in: where the device key signs, the user's agent and the device key that signs the user's acts. */
export interface SignedIn {
  readonly wall: Id;
  readonly agent: Id;
  readonly origin: Id;
  readonly key: Id;
  readonly deviceKey: OriginKey;
  readonly signer: Signer;
}

/** Signs an app user in on the front `front` and wall `wall` with the token key `publishable`, the ID token `token` (its nonce deviceNonce(key.publicBytes)) and the page's `origin`. */
export async function signIn(front: Front, wall: Id, publishable: string, token: string, origin: string | null, key?: OriginKey): Promise<SignedIn> {
  const device = key === undefined ? await OriginKey.generate() : key;
  const answer = await front.signIn(wall, { publishable, token, public: toBase64(device.publicBytes) }, origin);
  const signer = new Signer(device, { organization: answer.wall, origin: answer.origin, keyId: answer.key, agent: answer.agent, action: issueId() });
  return { ...answer, deviceKey: device, signer };
}
