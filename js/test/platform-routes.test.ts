// The senders of the platform's telemetry and operations, a wall's token keys and a webhook endpoint's enable: each request is the route
// table's method and path, and its proof is the key's signature over the hash the front reads (`Asked::request`, `request_hash`), written
// here field by field with the front's own numbers (crates/contract/src/wire/asked/mod.rs: Webhooks 17, TokenKeys 35). The one request of
// each call is read back by a scripted fetch: no front, no network.

import assert from "node:assert/strict";
import { createPublicKey, verify } from "node:crypto";
import { test } from "node:test";
import {
  AddTokenKeyBody,
  Claim,
  Domain,
  field,
  Fields,
  Front,
  fromBase64,
  Id,
  leaf,
  message,
  OriginKey,
  parseId,
  parseJson,
  pathOf,
  Place,
  PROOF_HEADER,
  Route,
  routes,
  Signer,
  SregRefusal,
  TokenKeySettingsBody,
  utf8,
} from "../src/index.js";

const WALL = parseId("01950000-0000-7000-8000-000000000001");
const SUBJECT = parseId("01950000-0000-7000-8000-000000000002");
const PLACE: Place = {
  organization: WALL,
  origin: parseId("01950000-0000-7000-8000-000000000003"),
  keyId: parseId("01950000-0000-7000-8000-000000000004"),
  agent: parseId("01950000-0000-7000-8000-000000000005"),
  action: parseId("01950000-0000-7000-8000-000000000006"),
};
const FACT = parseId("01950000-0000-7000-8000-000000000007");
const KEY = OriginKey.fromSecret(new Uint8Array(32).fill(7));
const SIGNER = new Signer(KEY, PLACE);
const SPKI_PREFIX = Buffer.from("302a300506032b6570032100", "hex");
const JSON_HEADERS = { "content-type": "application/json" };

interface Seen {
  readonly method: string;
  readonly target: string;
  readonly proof: Fields;
  /** The body sent, null when none was. */
  readonly body: string | null;
}

/** Runs `call` against a fetch that answers `status` and `answer`, and gives the one request sent with what the call gave. */
async function scripted<T>(status: number, answer: object, call: (front: Front) => Promise<T>): Promise<{ readonly seen: Seen; readonly result: T }> {
  const original = globalThis.fetch;
  const seen: Seen[] = [];
  globalThis.fetch = (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    const url = new URL(String(input));
    assert.ok(init !== undefined && init.method !== undefined, "the client names its method");
    const header = new Headers(init.headers).get(PROOF_HEADER);
    assert.ok(header !== null, "the request carries its proof");
    seen.push({ method: init.method, target: `${url.pathname}${url.search}`, proof: new Fields("proof", parseJson(header)), body: init.body === undefined ? null : String(init.body) });
    return new Response(JSON.stringify(answer), { status, headers: JSON_HEADERS });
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

/** Whether `proof` is the fixed key's signature, checked by node:crypto, over a claim of the fixed place that asks `hash`. */
function proves(proof: Fields, hash: Uint8Array): boolean {
  const claim: Claim = {
    organization: WALL,
    id: parseId(proof.text("id")),
    origin: PLACE.origin,
    agent: PLACE.agent,
    action: PLACE.action,
    payload: hash,
    custom: { case: "absent" },
  };
  const publicKey = createPublicKey({ key: Buffer.concat([SPKI_PREFIX, KEY.publicBytes]), format: "der", type: "spki" });
  return verify(null, message(claim, PLACE.keyId), publicKey, fromBase64(proof.text("signature")));
}

/** The hash a wall operation's proof signs, asked by the front's number `asked`. */
function wallHash(asked: bigint, seen: Seen): Uint8Array {
  const sent = seen.body === null ? "" : seen.body;
  return leaf(Domain.Command, [field.text("jowgik.front.read.1"), field.int(asked), field.id(WALL), field.text(seen.method), field.text(seen.target), field.bytes(utf8(sent))]);
}

/** The hash a platform request's proof signs. */
function platformHash(seen: Seen): Uint8Array {
  const sent = seen.body === null ? "" : seen.body;
  return leaf(Domain.Command, [field.text("jowgik.front.platform.1"), field.text(seen.method), field.text(seen.target), field.bytes(utf8(sent))]);
}

/** The request is `route`'s method and path with `ids` filled in, then `query`, and carries `body`. */
function sentTo(seen: Seen, route: Route, ids: { readonly [name: string]: Id }, query: string, body: object | null): void {
  assert.equal(seen.method, route.method);
  assert.equal(seen.target, `${pathOf(route, ids)}${query}`);
  assert.deepEqual(seen.body === null ? null : parseJson(seen.body), body);
}

const SETTINGS: AddTokenKeyBody & TokenKeySettingsBody = {
  origins: ["https://app.example.com"],
  issuers: [{ issuer: "https://issuer.example.com", discovery: "https://issuer.example.com/.well-known/openid-configuration", audience: "client" }],
  kind: "User",
  issuerFact: FACT,
  subjectFact: SUBJECT,
  role: SUBJECT,
  moreRoles: [FACT],
};
const WITH_TOKEN = { ...SETTINGS, tokenFact: FACT };
const TOKEN_KEY = { publishable: SUBJECT, settings: SETTINGS, agent: PLACE.agent, origin: PLACE.origin, key: PLACE.keyId, public: Buffer.alloc(32, 9).toString("base64"), standing: false };

test("enableWebhook sends the empty object to the endpoint's enable route and reads the endpoint", async () => {
  const hook = { id: SUBJECT, url: "https://example.com/hook", signingKeyId: PLACE.keyId, deliveries: [] };
  const { seen, result } = await scripted(200, hook, (front) => front.enableWebhook(SIGNER, SUBJECT));
  sentTo(seen, routes.enableWebhook, { wall: WALL, endpoint: SUBJECT }, "", {});
  assert.ok(proves(seen.proof, wallHash(17n, seen)));
  assert.equal(result.id, SUBJECT);
});

test("addTokenKey sends the settings, tokenFact left out when there is none, and reads the key", async () => {
  const plain = await scripted(200, TOKEN_KEY, (front) => front.addTokenKey(SIGNER, SETTINGS));
  sentTo(plain.seen, routes.addTokenKey, { wall: WALL }, "", SETTINGS);
  assert.ok(proves(plain.seen.proof, wallHash(35n, plain.seen)));
  assert.deepEqual(plain.result.settings, { ...SETTINGS, tokenFact: null });
  assert.equal(plain.result.standing, false);
  const kept = await scripted(200, { ...TOKEN_KEY, settings: WITH_TOKEN }, (front) => front.addTokenKey(SIGNER, WITH_TOKEN));
  sentTo(kept.seen, routes.addTokenKey, { wall: WALL }, "", { ...SETTINGS, tokenFact: FACT });
  assert.deepEqual(kept.result.settings, WITH_TOKEN);
});

test("tokenKeys reads each token key of the wall with no body sent", async () => {
  const { seen, result } = await scripted(200, { wall: WALL, keys: [TOKEN_KEY] }, (front) => front.tokenKeys(SIGNER));
  sentTo(seen, routes.tokenKeys, { wall: WALL }, "", null);
  assert.ok(proves(seen.proof, wallHash(35n, seen)));
  assert.deepEqual(result.keys.map((each) => each.publishable), [SUBJECT]);
});

test("tokenKeySettings sends the settings to the route of the id it names", async () => {
  const { seen, result } = await scripted(200, { ...TOKEN_KEY, standing: true }, (front) => front.tokenKeySettings(SIGNER, SUBJECT, SETTINGS));
  sentTo(seen, routes.tokenKeySettings, { wall: WALL, publishable: SUBJECT }, "", SETTINGS);
  assert.ok(proves(seen.proof, wallHash(35n, seen)));
  assert.equal(result.standing, true);
});

test("platformTelemetry is the portal's order with no body", async () => {
  const { seen, result } = await scripted(200, { contract: 32, since: 5, walls: [] }, (front) => front.platformTelemetry(SIGNER));
  sentTo(seen, routes.platformTelemetry, {}, "", null);
  assert.ok(proves(seen.proof, platformHash(seen)));
  assert.equal(result.since, 5n);
});

test("platformOperations signs its window, and the next page is asked with the next the page before gave", async () => {
  const window = { from: "2026-12-01T00:00:00Z", to: "2026-12-31T23:59:59Z" };
  const asked = "?from=2026-12-01T00%3A00%3A00Z&to=2026-12-31T23%3A59%3A59Z";
  const page = { ...window, total: 0, accepted: 0, refused: 0, codes: [], products: [], environments: [], next: SUBJECT };
  const first = await scripted(200, page, (front) => front.platformOperations(SIGNER, window));
  sentTo(first.seen, routes.platformOperations, {}, asked, null);
  assert.ok(proves(first.seen.proof, platformHash(first.seen)));
  const next = first.result.next;
  assert.ok(next !== null);
  const last = await scripted(200, { ...page, next: "" }, (front) => front.platformOperations(SIGNER, { ...window, limit: 100, after: next }));
  sentTo(last.seen, routes.platformOperations, {}, `${asked}&limit=100&after=${SUBJECT}`, null);
  assert.ok(proves(last.seen.proof, platformHash(last.seen)));
  assert.equal(last.result.next, null);
});

test("a proof is of its own request alone, and the front's refusal is thrown with its code", async () => {
  const { seen } = await scripted(200, { wall: WALL, keys: [] }, (front) => front.tokenKeys(SIGNER));
  assert.equal(proves(seen.proof, wallHash(17n, seen)), false, "another asked number");
  assert.equal(proves(seen.proof, wallHash(35n, { ...seen, target: `${seen.target}?x=1` })), false, "another target");
  assert.equal(proves(seen.proof, platformHash(seen)), false, "a platform request's hash");
  const refused = { code: "JG1821", says: "The wall holds its token key.", next: "Change the settings of the one it holds." };
  await assert.rejects(
    scripted(409, refused, (front) => front.addTokenKey(SIGNER, SETTINGS)),
    (thrown: Error) => thrown instanceof SregRefusal && thrown.code === "JG1821" && thrown.status === 409,
  );
});
