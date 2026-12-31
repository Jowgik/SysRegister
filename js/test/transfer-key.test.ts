// The idempotency key of a transfer in the TypeScript SDK (src/money.ts): `Ledger.transfer` signs the key its `Why` names as the custom key of
// the claim inside the signed command, and signs the claim's own id when none is named. The front here is a script that keeps what it was sent.

import assert from "node:assert/strict";
import { createPublicKey, verify } from "node:crypto";
import { test } from "node:test";
import { Claim, fromBase64, Id, idBytes, issueId, KeyFile, keyNameOf, ledger, message, parseId, SECRET_PREFIX, Why } from "../src/index.js";

const SPKI_PREFIX = Buffer.from("302a300506032b6570032100", "hex");

/** Where a stored command holds its claim (`encode` and `putReceived`): after the 8 bytes of the trigger's case, five ids, the payload, the custom key's case. */
const CLAIM_AT = 8;
const ID_BYTES = 16;
const PAYLOAD_AT = CLAIM_AT + 5 * ID_BYTES;
const CUSTOM_AT = PAYLOAD_AT + 32;
const CUSTOM_KEY_CASE = 2n;

function idAt(command: Buffer, at: number): Id {
  const hex = command.subarray(at, at + ID_BYTES).toString("hex");
  return parseId([hex.slice(0, 8), hex.slice(8, 12), hex.slice(12, 16), hex.slice(16, 20), hex.slice(20)].join("-"));
}

/** The claim id and the custom key of a sent command, once its signature is proven to be `file`'s over a claim that holds that key. */
function signedKey(file: KeyFile, command: Buffer): { readonly id: Id; readonly custom: string } {
  assert.equal(command.readBigInt64BE(CUSTOM_AT), CUSTOM_KEY_CASE, "the claim holds a custom key");
  const textAt = CUSTOM_AT + 16;
  const keyAt = textAt + Number(command.readBigUInt64BE(CUSTOM_AT + 8));
  const custom = command.subarray(textAt, keyAt).toString("utf8");
  const claim: Claim = {
    organization: idAt(command, CLAIM_AT),
    id: idAt(command, CLAIM_AT + ID_BYTES),
    origin: idAt(command, CLAIM_AT + 2 * ID_BYTES),
    agent: idAt(command, CLAIM_AT + 3 * ID_BYTES),
    action: idAt(command, CLAIM_AT + 4 * ID_BYTES),
    payload: command.subarray(PAYLOAD_AT, CUSTOM_AT),
    custom: { case: "key", text: custom },
  };
  const publicKey = createPublicKey({ key: Buffer.concat([SPKI_PREFIX, file.key.publicBytes]), format: "der", type: "spki" });
  const signatureAt = keyAt + ID_BYTES;
  assert.ok(verify(null, message(claim, idAt(command, keyAt)), publicKey, command.subarray(signatureAt, signatureAt + 64)), "the signature covers the claim and its custom key");
  return { id: claim.id, custom };
}

/** The one command a transfer under `why` sends, with the key file that signed it. */
async function transferred(why?: Why): Promise<{ readonly file: KeyFile; readonly command: Buffer }> {
  const file = await KeyFile.made();
  const project = issueId();
  const secret = SECRET_PREFIX + Buffer.concat([file.key.exportSecret(), idBytes(project), idBytes(file.origin), idBytes(file.id)]).toString("base64url");
  const place = { key: file.id, name: "dev service",
    key_name: keyNameOf("sandbox", file.id),
    reason: "a test key",
    developer: issueId(),
    tag: "service",
    role: "read-write", environment: "sandbox", origin: file.origin, project: { wall: project, agent: issueId() }, environment_wall: { wall: issueId(), agent: issueId() } };
  const commands: Buffer[] = [];
  const original = globalThis.fetch;
  globalThis.fetch = (async (_url: string, init?: RequestInit) => {
    if (init?.method !== "POST") {
      return new Response(JSON.stringify(place), { status: 200 });
    }
    const sent = JSON.parse(String(init.body)) as { readonly command: string };
    commands.push(Buffer.from(fromBase64(sent.command)));
    return new Response(JSON.stringify({ outcome: "applied", transaction: issueId(), time: 1, units: [], started: [] }), { status: 200 });
  }) as typeof fetch;
  try {
    const moves = [{ currency: "KRW", amount: 1000, from: issueId(), to: issueId() }];
    const bank = ledger({ url: "http://example.invalid", secretKey: secret });
    await (why === undefined ? bank.transfer(moves) : bank.transfer(moves, why));
  } finally {
    globalThis.fetch = original;
  }
  const [command] = commands;
  if (command === undefined || commands.length !== 1) {
    throw new Error(`a transfer sent ${commands.length} commands`);
  }
  return { file, command };
}

test("a transfer sent with an idempotency key carries that key in the signed claim", async () => {
  const { file, command } = await transferred({ reason: "pays", idempotencyKey: "pay-order-42" });
  assert.equal(signedKey(file, command).custom, "pay-order-42");
});

test("a transfer sent with no idempotency key carries its claim's id as the key", async () => {
  const { file, command } = await transferred();
  const signed = signedKey(file, command);
  assert.equal(signed.custom, signed.id);
});
