// The exact text of every request body the client sends, held as written here byte for byte: the front reads a body by its fields and a
// proof signs its bytes, so a change of a body's type must change none of them. No front is needed: each request is answered with a refusal.

import assert from "node:assert/strict";
import { test } from "node:test";
import { bodyHash, Fields, Front, issueId, OriginKey, parseId, parseJson, Place, Signer, SregRefusal, toBase64 } from "../src/index.js";

const WALL = parseId("01950000-0000-7000-8000-000000000001");
const PRODUCT = parseId("01950000-0000-7000-8000-000000000002");
const UNIT = parseId("01950000-0000-7000-8000-000000000007");
const DEVELOPER = parseId("01950000-0000-7000-8000-000000000008");
const KEY_ID = parseId("01950000-0000-7000-8000-000000000004");
const PLACE: Place = {
  organization: WALL,
  origin: parseId("01950000-0000-7000-8000-000000000003"),
  keyId: KEY_ID,
  agent: parseId("01950000-0000-7000-8000-000000000005"),
  action: parseId("01950000-0000-7000-8000-000000000006"),
};
const SIGNER = new Signer(OriginKey.fromSecret(new Uint8Array(32).fill(7)), PLACE);
const COMMAND = { bytes: new Uint8Array([1, 2, 3]), transaction: UNIT, operation: null, operations: [] };
const FOUNDING_KEY = { origin: "o", id: "i", agent: "a", public: "p" };
const KEY_TEXT = '{"origin":"o","id":"i","agent":"a","public":"p"}';

/** The body of the one request `call` sends, which the scripted front refuses. */
async function sent(call: (front: Front) => Promise<unknown>): Promise<string> {
  const original = globalThis.fetch;
  const seen: string[] = [];
  globalThis.fetch = (async (_input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    assert.ok(init !== undefined && typeof init.body === "string", "the request carries a body of text");
    seen.push(init.body);
    return new Response('{"code":"JG1539"}', { status: 409, headers: { "content-type": "application/json" } });
  }) as typeof fetch;
  try {
    await assert.rejects(call(new Front("http://front.invalid")), SregRefusal);
  } finally {
    globalThis.fetch = original;
  }
  const first = seen[0];
  assert.ok(first !== undefined && seen.length === 1, "one request");
  return first;
}

/** The text of `proof`: the signer's own ids in their places, and the claim's id and signature, which each request makes new. */
function proofText(proof: Fields, action: string, custom: string): string {
  return `{"id":"${proof.text("id")}","origin":"${PLACE.origin}","agent":"${PLACE.agent}","action":"${action}","key":"${KEY_ID}","signature":"${proof.text("signature")}"${custom}}`;
}

function proofIn(body: string, name: string): Fields {
  return new Fields("body", parseJson(body)).object(name);
}

test("each body with no proof in it is the exact text written here", async () => {
  const portal = SIGNER;
  const cases: readonly (readonly [string, (front: Front) => Promise<unknown>])[] = [
    ['{"environment":"sandbox"}', (front) => front.issueOrganization(portal, "sandbox")],
    [`{"command":"c","key":${KEY_TEXT}}`, (front) => front.createOrganization(portal, WALL, { command: "c", key: FOUNDING_KEY })],
    [`{"command":"c","key":${KEY_TEXT},"environment":"live"}`, (front) => front.createOrganization(portal, WALL, { command: "c", key: FOUNDING_KEY }, "live")],
    ['{"command":"AQID"}', (front) => front.act(WALL, COMMAND)],
    ['{"account":"dev@example.test","organization":"Acme"}', (front) => front.startDeveloper(portal, { account: "dev@example.test", organization: "Acme" })],
    [
      '{"account":"dev@example.test","organization":"Acme","carried":{"developer":"d","organization":"o"}}',
      (front) => front.startDeveloper(portal, { account: "dev@example.test", organization: "Acme", carried: { developer: "d", organization: "o" } }),
    ],
    [
      `{"developer":"d","organization":"o","name":"Shop","project":{"wall":"w"},"product":"p","live":{"wall":"l","command":"c","key":${KEY_TEXT}},"sandbox":{"wall":"s"}}`,
      (front) =>
        front.addProduct(portal, { developer: "d", organization: "o", name: "Shop", project: { wall: "w" }, product: "p", live: { wall: "l", command: "c", key: FOUNDING_KEY }, sandbox: { wall: "s" } }),
    ],
    ['{"developer":"d","sandbox":{"wall":"s"}}', (front) => front.addMember(portal, PRODUCT, { developer: "d", sandbox: { wall: "s" } })],
    ['{"developer":"d"}', (front) => front.deleteProduct(portal, PRODUCT, { developer: "d" })],
    ['{"developer":"d"}', (front) => front.endKey(portal, PRODUCT, KEY_ID, { developer: "d" })],
    [
      '{"developer":"d","environment":"production","name":"n","reason":"r","tag":"service","role":"read"}',
      (front) => front.newKey(portal, PRODUCT, { developer: "d", environment: "production", name: "n", reason: "r", tag: "service", role: "read" }),
    ],
    ['{"url":"https://hooks.example.test/a"}', (front) => front.addWebhook(SIGNER, "https://hooks.example.test/a")],
    ['{"version":3}', (front) => front.addReadinessRun(SIGNER, 3)],
    ['{"version":3,"suiteExit":0}', (front) => front.addReadinessRun(SIGNER, 3, 0)],
    ["{}", (front) => front.exportWall(SIGNER)],
    [`{"kind":"act","id":"${UNIT}"}`, (front) => front.verify(SIGNER, "act", UNIT)],
    ['{"key":"op-1"}', (front) => front.reserveEffect(SIGNER, "op-1")],
    ['{"key":"op-1"}', (front) => front.confirmEffect(SIGNER, "op-1")],
    ['{"key":"op-1"}', (front) => front.releaseEffect(SIGNER, "op-1")],
    ['{"key":"op-1"}', (front) => front.reconcileEffect(SIGNER, "op-1")],
    ['{"publishable":"pub-1","token":"t","public":"p"}', (front) => front.signIn(WALL, { publishable: "pub-1", token: "t", public: "p" }, null)],
  ];
  for (const [text, call] of cases) {
    assert.equal(await sent(call), text);
  }
});

test("each body that carries a proof is the exact text written here, the proof's fields in its one order", async () => {
  const read = await sent((front) => front.readFacts(SIGNER, UNIT));
  assert.equal(read, `{"unit":"${UNIT}","proof":${proofText(proofIn(read, "proof"), PLACE.action, "")}}`);

  const written = await sent((front) => front.translate(SIGNER, WALL, '{"reason":"r"}'));
  assert.equal(written, `{"project":"${WALL}","body":"{\\"reason\\":\\"r\\"}","proof":${proofText(proofIn(written, "proof"), PLACE.action, "")}}`);

  const looked = await sent((front) => front.namedUnit(SIGNER, WALL, UNIT, ["status", "price"]));
  assert.equal(looked, `{"project":"${WALL}","names":["status","price"],"proof":${proofText(proofIn(looked, "proof"), PLACE.action, "")}}`);

  const text = '{"reason":"r"}';
  const hash = toBase64(bodyHash(text));
  const act = await sent((front) => front.actText(SIGNER, text, 1, { reason: "r", idempotencyKey: "order-42" }));
  const proof = proofIn(act, "proof");
  assert.equal(act, `{"body":"{\\"reason\\":\\"r\\"}","hash":"${hash}","proof":${proofText(proof, proof.text("action"), ',"custom":"order-42"')}}`);

  const factored = await sent((front) => front.actFactored(WALL, COMMAND, { at: 9n, proof: SIGNER.proof(new Uint8Array(32)) }));
  const second = proofIn(factored, "second_factor").object("proof");
  assert.equal(factored, `{"command":"AQID","second_factor":{"at":9,"proof":${proofText(second, PLACE.action, "")}}}`);
});

test("a deploy's body is sent as its fields were written, none added and none left out", async () => {
  const id = issueId();
  const proof = { id, origin: "o", agent: "a", action: "x", key: "k", signature: "s" };
  const proofs = `{"id":"${id}","origin":"o","agent":"a","action":"x","key":"k","signature":"s"}`;
  const body = await sent((front) =>
    front.deploy(WALL, {
      definitions: "kinds",
      environment: "sandbox",
      wall: DEVELOPER,
      project_proof: proof,
      wall_proof: proof,
      acts: [{ wall: DEVELOPER, command: "c" }],
      ends_kinds: true,
      reason: "the first release",
    }),
  );
  assert.equal(
    body,
    `{"definitions":"kinds","environment":"sandbox","wall":"${DEVELOPER}","project_proof":${proofs},"wall_proof":${proofs},"acts":[{"wall":"${DEVELOPER}","command":"c"}],"ends_kinds":true,"reason":"the first release"}`,
  );
});
