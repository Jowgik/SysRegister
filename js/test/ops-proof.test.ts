// The proof of a wall's operations routes (contract 16; defects.md row 116): `operationHash` is `Asked::request`
// (crates/contract/src/wire.rs:470-479), byte for byte, for each of the seven routes, and each client call sends the proof of that hash
// over the exact target and body it sends, read back by a scripted fetch (no front, no database, no network).
//
// How the expected digests were made: no Rust toolchain is installed on this machine and builds run only on a Spot box (working_style.md
// rule 26), so the Rust test that would write them (a `crates/cli/tests` file beside bytes.rs, outside this lane's paths) is not run here.
// They were computed by a Python script that imports no SDK code: it writes the leaf's input from the Rust source alone, the Command
// domain's tag 0x14 (crates/base/src/leaf.rs:59), then the six fields `Asked::request` names (wire.rs:471-478), each fed as
// leaf.rs:100-130 feeds it (Text: 0x06, a 4-byte big-endian length, the UTF-8; Int: 0x04, 8 bytes big-endian; Id: 0x01, 16 bytes;
// Bytes: 0x07, a 4-byte big-endian length, the bytes), with the numbers of wire.rs:410-414 (Acts 16 to Verify 20) and READ_TAG
// "jowgik.front.read.1", and took Python hashlib's sha256 of it.

import assert from "node:assert/strict";
import { createPublicKey, verify } from "node:crypto";
import { test } from "node:test";
import {
  actsQuery,
  Claim,
  Fields,
  Front,
  fromBase64,
  message,
  operationHash,
  OperationsRoute,
  OriginKey,
  parseId,
  parseJson,
  pathOf,
  Place,
  PROOF_HEADER,
  routes,
  Signer,
  SregRefusal,
  toHex,
  utf8,
  WireError,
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
const KEY = OriginKey.fromSecret(new Uint8Array(32).fill(7));
const SIGNER = new Signer(KEY, PLACE);
const BASE = `/v1/walls/${WALL}`;
const FILTERED = `${BASE}/acts?agent=${SUBJECT}&code=JG1213&from=2026-12-01T00%3A00%3A00Z&to=2026-12-31T23%3A59%3A59Z`;

interface Case {
  readonly name: OperationsRoute;
  readonly target: string;
  /** The body's exact text, empty for a GET (the front hashes a GET's empty body). */
  readonly body: string;
  /** sha256 of the leaf input `Asked::request` writes for this route, wall, target and body, made as the header says. */
  readonly digest: string;
}

const CASES: readonly Case[] = [
  { name: "actsOf", target: `${BASE}/acts`, body: "", digest: "4980f6ba82d5c6d9dd85d230b2cfae4bc99e14910fb9c381516e690bf85756ac" },
  { name: "actsOf", target: FILTERED, body: "", digest: "588f0de30141684386aafeaf9f6eee371cabca312e6cfa98e112a5bd348c40bc" },
  { name: "webhooks", target: `${BASE}/webhooks`, body: "", digest: "832138bb22f9d30836d4f53070f952c10474460cacac061b883ac4cad2c6c236" },
  { name: "addWebhook", target: `${BASE}/webhooks`, body: '{"url":"https://example.com/hook"}', digest: "f072dc4b6d13097473eb9adcd2f96427e7cc6698e2bc791c2e8006983281e042" },
  { name: "readinessRuns", target: `${BASE}/readiness-runs`, body: "", digest: "6a9aad9c9518c1c01a3ee624c6289c31cf3f78fc33132e8a637dab5ccf7e89f1" },
  { name: "addReadinessRun", target: `${BASE}/readiness-runs`, body: '{"version":1}', digest: "d3e56870200a308856d3900fa5b770ec8d0f5c7d29b066560d42c01828c92a78" },
  { name: "exports", target: `${BASE}/exports`, body: "{}", digest: "2d2eac5ecb3fd0f9602d9e5d8065355952890147a75b6227c3ede02bf44fd7b3" },
  { name: "verify", target: `${BASE}/verify`, body: `{"kind":"act","id":"${SUBJECT}"}`, digest: "bd7bb9f21f78459fa2548447b356bfdf0d5dcffb16428fb84663b7ab0c367e81" },
];

const SPKI_PREFIX = Buffer.from("302a300506032b6570032100", "hex");

/** Whether `proof` is the fixed key's Ed25519 signature, checked by node:crypto, over a claim of the fixed place that asks `hash`. */
function proves(proof: Fields, hash: Uint8Array): boolean {
  const claim: Claim = {
    organization: WALL,
    id: parseId(proof.text("id")),
    origin: parseId(proof.text("origin")),
    agent: parseId(proof.text("agent")),
    action: parseId(proof.text("action")),
    payload: hash,
    custom: { case: "absent" },
  };
  if (claim.origin !== PLACE.origin || claim.agent !== PLACE.agent || claim.action !== PLACE.action || proof.has("custom")) {
    return false;
  }
  const publicKey = createPublicKey({ key: Buffer.concat([SPKI_PREFIX, KEY.publicBytes]), format: "der", type: "spki" });
  return verify(null, message(claim, parseId(proof.text("key"))), publicKey, fromBase64(proof.text("signature")));
}

test("the hash of each operations route is the bytes Asked::request makes for the same wall, method, target and body", () => {
  for (const each of CASES) {
    assert.equal(toHex(operationHash(each.name, WALL, each.target, utf8(each.body))), each.digest, `${routes[each.name].method} ${each.target}`);
  }
});

test("the acts filter is written as the front reads it, and no filter writes no query", () => {
  assert.equal(actsQuery({}), null);
  assert.equal(`${BASE}/acts?${actsQuery({ agent: SUBJECT, code: "JG1213", from: "2026-12-01T00:00:00Z", to: "2026-12-31T23:59:59Z" })}`, FILTERED);
});

test("a changed method, target, body, wall or route asks another hash", () => {
  const sent = utf8('{"url":"https://example.com/hook"}');
  const held = toHex(operationHash("addWebhook", WALL, `${BASE}/webhooks`, sent));
  const others = [
    operationHash("webhooks", WALL, `${BASE}/webhooks`, sent),
    operationHash("addWebhook", WALL, `${BASE}/webhooks?x=1`, sent),
    operationHash("addWebhook", WALL, `${BASE}/webhooks`, utf8('{"url": "https://example.com/hook"}')),
    operationHash("addWebhook", SUBJECT, `${BASE}/webhooks`, sent),
    operationHash("addReadinessRun", WALL, `${BASE}/webhooks`, sent),
  ];
  for (const other of others) {
    assert.notEqual(toHex(other), held);
  }
});

interface Seen {
  readonly method: string;
  readonly target: string;
  readonly proof: Fields;
  /** The body sent, null when none was. */
  readonly body: string | null;
}

/** Runs `call` against a fetch that answers `status` and `answer` and records the one request sent. */
async function scripted<T>(status: number, answer: object, call: (front: Front) => Promise<T>): Promise<{ readonly seen: Seen; readonly result: T }> {
  const original = globalThis.fetch;
  const seen: Seen[] = [];
  globalThis.fetch = (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    const url = new URL(String(input));
    assert.ok(init !== undefined && init.method !== undefined, "the client names its method");
    const header = new Headers(init.headers).get(PROOF_HEADER);
    assert.ok(header !== null, "every operations request carries its proof");
    const body = init.body === undefined ? null : String(init.body);
    seen.push({ method: init.method, target: `${url.pathname}${url.search}`, proof: new Fields("proof", parseJson(header)), body });
    return new Response(JSON.stringify(answer), { status, headers: { "content-type": "application/json" } });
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

/** The request seen is the case's (a GET with no body), and its proof signs the case's digest. */
function sentAs(seen: Seen, each: Case): void {
  const method = routes[each.name].method;
  assert.equal(seen.method, method);
  assert.equal(seen.target, each.target);
  assert.equal(seen.body, method === "GET" ? null : each.body);
  assert.ok(proves(seen.proof, Uint8Array.from(Buffer.from(each.digest, "hex"))), `the proof of ${each.name} signs Asked::request's hash`);
}

function caseOf(at: number): Case {
  const each = CASES[at];
  assert.ok(each !== undefined);
  return each;
}

const ACT_ROW = { id: SUBJECT, at: "2026-12-16T00:00:00Z", agent: PLACE.agent, outcome: "refused", code: "JG1213", words: "w", next: "n", called: null, operation: null, operations: [] };

test("actsOf sends the filtered target with its proof and reads each act", async () => {
  const { seen, result } = await scripted(200, { acts: [ACT_ROW, { ...ACT_ROW, outcome: "accepted", code: null, words: "", next: "" }], next: "" }, (front) =>
    front.actsOf(SIGNER, { agent: SUBJECT, code: "JG1213", from: "2026-12-01T00:00:00Z", to: "2026-12-31T23:59:59Z" }),
  );
  sentAs(seen, caseOf(1));
  assert.deepEqual(result.acts.map((act) => [act.outcome, act.code]), [["refused", "JG1213"], ["accepted", null]]);
  const plain = await scripted(200, { acts: [], next: "" },(front) => front.actsOf(SIGNER, {}));
  sentAs(plain.seen, caseOf(0));
  await assert.rejects(scripted(200, { acts: [{ ...ACT_ROW, outcome: "applied" }] }, (front) => front.actsOf(SIGNER, {})), WireError);
});

test("webhooks and addWebhook send their proofs and read each endpoint", async () => {
  const hook = { id: SUBJECT, url: "https://example.com/hook", signingKeyId: PLACE.keyId, deliveries: [{ at: "2026-12-16T00:00:00Z", outcome: "failed", httpStatus: null, attempts: 2 }] };
  const listed = await scripted(200, { webhooks: [hook] }, (front) => front.webhooks(SIGNER));
  sentAs(listed.seen, caseOf(2));
  assert.equal(listed.result.webhooks[0]?.deliveries[0]?.httpStatus, null);
  const added = await scripted(200, { ...hook, deliveries: [] }, (front) => front.addWebhook(SIGNER, "https://example.com/hook"));
  sentAs(added.seen, caseOf(3));
  assert.equal(added.result.signingKeyId, PLACE.keyId);
});

test("readinessRuns and addReadinessRun send their proofs and read each run", async () => {
  const run = { id: SUBJECT, version: 1, openedAt: "2026-12-16T00:00:00Z", closedAt: "2026-12-16T00:00:01Z", checks: [{ number: 4, outcome: "failed", words: "Not measured" }] };
  const listed = await scripted(200, { runs: [run] }, (front) => front.readinessRuns(SIGNER));
  sentAs(listed.seen, caseOf(4));
  const added = await scripted(200, run, (front) => front.addReadinessRun(SIGNER, 1));
  sentAs(added.seen, caseOf(5));
  assert.equal(added.result.checks[0]?.outcome, "failed");
});

test("exportWall sends the empty object with its proof and the front's JG1595 is a refusal", async () => {
  const refused = { code: "JG1595", says: "The export of a wall to plain Postgres is not built.", next: "Ask Jowgik for the export route when its design lands." };
  const failure = await scripted(501, refused, (front) => front.exportWall(SIGNER)).then(
    () => null,
    (thrown: Error) => thrown,
  );
  assert.ok(failure instanceof SregRefusal && failure.code === "JG1595" && failure.status === 501, "the export is refused with JG1595");
  const made = await scripted(200, { id: SUBJECT, madeAt: "2026-12-16T00:00:00Z", tables: [], download: "d" }, (front) => front.exportWall(SIGNER));
  sentAs(made.seen, caseOf(6));
});

test("verify sends the subject with its proof and reads the head's 32 bytes; another length or kind is a wire error", async () => {
  const root = Buffer.alloc(32, 9).toString("base64");
  const answer = { kind: "act", id: SUBJECT, headSealedAt: "2026-12-16T00:00:00Z", headRoot: root, holds: true, words: "The act is under the wall's sealed head." };
  const checked = await scripted(200, answer, (front) => front.verify(SIGNER, "act", SUBJECT));
  sentAs(checked.seen, caseOf(7));
  assert.equal(checked.result.headRoot.length, 32);
  await assert.rejects(scripted(200, { ...answer, headRoot: Buffer.alloc(31).toString("base64") }, (front) => front.verify(SIGNER, "act", SUBJECT)), WireError);
  await assert.rejects(scripted(200, { ...answer, kind: "unit" }, (front) => front.verify(SIGNER, "act", SUBJECT)), WireError);
});

test("the seven operations routes are the routes the SDK lists", () => {
  const listed = new Set<string>(CASES.map((each) => `${routes[each.name].method} ${pathOf(routes[each.name], {})}`));
  assert.deepEqual([...listed].sort(), [
    "GET /v1/walls/{wall}/acts",
    "GET /v1/walls/{wall}/readiness-runs",
    "GET /v1/walls/{wall}/webhooks",
    "POST /v1/walls/{wall}/exports",
    "POST /v1/walls/{wall}/readiness-runs",
    "POST /v1/walls/{wall}/verify",
    "POST /v1/walls/{wall}/webhooks",
  ]);
});
