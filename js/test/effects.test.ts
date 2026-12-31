// The typed effect routes (contract 32): reserve, confirm, release and reconcile under one stable operation key, their
// EffectAnswerBody decoder and the proof each call signs (`Asked::request` numbers 37 to 40, crates/contract/src/wire/asked/mod.rs).

import assert from "node:assert/strict";
import { createPublicKey, verify } from "node:crypto";
import { test } from "node:test";
import {
  Claim,
  EffectAnswerBody,
  Fields,
  Front,
  fromBase64,
  message,
  OriginKey,
  parseId,
  parseJson,
  Place,
  PROOF_HEADER,
  Signer,
  WireError,
} from "../src/index.js";

const WALL = parseId("01950000-0000-7000-8000-000000000001");
const PERMIT = parseId("01950000-0000-7000-8000-000000000002");
const PLACE: Place = {
  organization: WALL,
  origin: parseId("01950000-0000-7000-8000-000000000003"),
  keyId: parseId("01950000-0000-7000-8000-000000000004"),
  agent: parseId("01950000-0000-7000-8000-000000000005"),
  action: parseId("01950000-0000-7000-8000-000000000006"),
};
const KEY = OriginKey.fromSecret(new Uint8Array(32).fill(7));
const SIGNER = new Signer(KEY, PLACE);
const BASE = `/v1/walls/${WALL}/effects`;
const SPKI_PREFIX = Buffer.from("302a300506032b6570032100", "hex");

interface Seen {
  readonly method: string;
  readonly target: string;
  readonly proof: Fields;
  readonly body: string | null;
}

async function scripted<T>(answer: object, call: (front: Front) => Promise<T>): Promise<{ readonly seen: Seen; readonly result: T }> {
  const original = globalThis.fetch;
  const seen: Seen[] = [];
  globalThis.fetch = (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    const url = new URL(String(input));
    assert.ok(init !== undefined && init.method !== undefined, "the client names its method");
    const header = new Headers(init.headers).get(PROOF_HEADER);
    assert.ok(header !== null, "every effect request carries its proof");
    seen.push({ method: init.method, target: `${url.pathname}${url.search}`, proof: new Fields("proof", parseJson(header)), body: init.body === undefined ? null : String(init.body) });
    return new Response(JSON.stringify(answer), { status: 200, headers: { "content-type": "application/json" } });
  }) as typeof fetch;
  try {
    const result = await call(new Front("http://front.invalid"));
    const first = seen[0];
    assert.ok(first !== undefined && seen.length === 1, "one request");
    return { seen: first, result };
  } finally {
    globalThis.fetch = original;
  }
}

function proves(proof: Fields, digest: string): boolean {
  const claim: Claim = {
    organization: WALL,
    id: parseId(proof.text("id")),
    origin: parseId(proof.text("origin")),
    agent: parseId(proof.text("agent")),
    action: parseId(proof.text("action")),
    payload: Uint8Array.from(Buffer.from(digest, "hex")),
    custom: { case: "absent" },
  };
  if (claim.origin !== PLACE.origin || claim.agent !== PLACE.agent || claim.action !== PLACE.action || proof.has("custom")) {
    return false;
  }
  const publicKey = createPublicKey({ key: Buffer.concat([SPKI_PREFIX, KEY.publicBytes]), format: "der", type: "spki" });
  return verify(null, message(claim, parseId(proof.text("key"))), publicKey, fromBase64(proof.text("signature")));
}

test("each effect route sends its key with a proof over Asked::request number 37 to 40 and reads EffectAnswerBody", async () => {
  const cases = [
    { method: "reserveEffect", path: `${BASE}/reserve`, digest: "bfb1965eeb1918fa5da6a11daac116b1f9334249ff65d90fee5d8732c87d04d8", answer: { key: "op-1", state: "reserved", permitConsumed: false, outboxState: null, at: 9 } },
    { method: "confirmEffect", path: `${BASE}/confirm`, digest: "0c9f45906ba4031e91900633f6f17ae9711b26ff3dd75926560168ad4fd7c32b", answer: { key: "op-1", state: "applied", permit: PERMIT, permitConsumed: true, outboxState: "pending", outboxOwner: PLACE.agent, outboxClaimedUntil: 10, at: 9 } },
    { method: "releaseEffect", path: `${BASE}/release`, digest: "facb8a0ea6d7fd073b80925d0e3750df57a77bc1182320faf17e71db1b1413a0", answer: { key: "op-1", state: "declined", permitConsumed: false, outboxState: "declined", at: 9 } },
    { method: "reconcileEffect", path: `${BASE}/reconcile`, digest: "c8e71a2cfb67785518f2a90df343f2192572b73788ed01d0465d572129333599", answer: { key: "op-1", state: "reconciled", permitConsumed: false, outboxState: "reconciled", at: 9 } },
  ] as const;
  for (const each of cases) {
    const { seen, result } = await scripted(each.answer, (front) => front[each.method](SIGNER, "op-1"));
    assert.equal(seen.method, "POST");
    assert.equal(seen.target, each.path);
    assert.equal(seen.body, '{"key":"op-1"}');
    assert.ok(proves(seen.proof, each.digest), `the proof of ${each.method} signs Asked::request's hash`);
    const answer: EffectAnswerBody = result;
    assert.equal(answer.key, "op-1");
    assert.equal(answer.at, 9n);
    assert.equal(answer.state, each.answer.state);
    assert.equal(answer.outboxState, each.answer.outboxState);
  }
});

test("an effect answer with a state or an outbox state outside the closed words is a WireError, and a null state reads null", async () => {
  const answer = { key: "op-1", state: null, permitConsumed: false, outboxState: null, at: 9 };
  const { result } = await scripted(answer, (front) => front.reserveEffect(SIGNER, "op-1"));
  assert.equal(result.state, null);
  assert.equal(result.outboxState, null);
  assert.equal(result.permit, null);
  assert.equal(result.outboxOwner, null);
  assert.equal(result.outboxClaimedUntil, null);
  await assert.rejects(scripted({ ...answer, state: "pending" }, (front) => front.reserveEffect(SIGNER, "op-1")), WireError);
  await assert.rejects(scripted({ ...answer, outboxState: "applied" }, (front) => front.reserveEffect(SIGNER, "op-1")), WireError);
  await assert.rejects(scripted({ ...answer, at: 9.5 }, (front) => front.reserveEffect(SIGNER, "op-1")), WireError);
});
