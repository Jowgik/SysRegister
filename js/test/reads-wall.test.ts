// The wall reads of reads_wall.ts against a scripted fetch: each method sends the method and path its route has in docs/contract.json, the
// query pairs the contract names, no body, and a proof over the hash the front checks. The hash is written here from its fields, each
// route's number being the one crates/contract/src/wire/asked/mod.rs gives it, so a wrong pairing in wire.ts fails.

import assert from "node:assert/strict";
import { createPublicKey, verify } from "node:crypto";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import {
  Claim,
  Domain,
  field,
  Fields,
  Front,
  fromBase64,
  leaf,
  message,
  OriginKey,
  parseId,
  parseJson,
  Place,
  PROOF_HEADER,
  routes,
  Signer,
  SregRefusal,
  WALL_READ_FILTERS,
  WireError,
} from "../src/index.js";

const WALL = parseId("01950000-0000-7000-8000-000000000001");
const SUBJECT = parseId("01950000-0000-7000-8000-000000000002");
const MEASURE = parseId("01950000-0000-7000-8000-000000000007");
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
const READ_TAG = "jowgik.front.read.1";
const SPKI_PREFIX = Buffer.from("302a300506032b6570032100", "hex");
const FROM = "2026-12-01T00:00:00Z";
const TO = "2026-12-31T23:59:59Z";

const METER = { measuredAt: FROM, source: "s", status: "measured", unit: "count", value: 3 };
const TIME_METER = { measuredAt: FROM, source: "s", status: "unknown", unit: "time", value: null };
const USAGE = {
  acts: METER, awakeSeconds: METER, clientErrors: METER, cpuSeconds: METER, databaseBytes: METER, days: [], egressBytes: METER,
  headStoreBytes: METER, inboundBytes: METER, lastPauseAt: TIME_METER, lastWakeAt: TIME_METER, monthlyActiveUsers: METER,
  pausedSeconds: METER, period: { start: FROM, end: TO }, reads: METER, requests: METER, serverErrors: METER, writes: METER,
};
const STOOD = { facts: [], holdings: [{ measure: MEASURE, net: 500 }], stood: true, transaction: SUBJECT, unit: SUBJECT, version: 2 };

/** One call of a wall read: what it sends and one value its answer is read to. */
interface Case {
  readonly name: keyof typeof routes;
  /** The number `Asked` gives the route in the front. */
  readonly asked: bigint;
  readonly target: string;
  readonly answer: object;
  readonly call: (front: Front) => Promise<string | number | bigint | boolean | null | undefined>;
  readonly read: string | number | bigint | boolean | null;
}

const CASES: readonly Case[] = [
  { name: "unitCounts", asked: 22n, target: `${BASE}/units/count`, answer: { kinds: [{ kind: "Car", units: 4 }], total: 4 }, call: async (front) => (await front.unitCounts(SIGNER, {})).kinds[0]?.units, read: 4 },
  { name: "unitCounts", asked: 22n, target: `${BASE}/units/count?kind=Car%20%26%20Van`, answer: { kinds: [], total: 0 }, call: async (front) => (await front.unitCounts(SIGNER, { kind: "Car & Van" })).total, read: 0 },
  { name: "usage", asked: 15n, target: `${BASE}/usage`, answer: USAGE, call: async (front) => (await front.usage(SIGNER)).acts.value, read: 3 },
  { name: "actCounts", asked: 16n, target: `${BASE}/acts/count?from=2026-12-01T00%3A00%3A00Z&to=2026-12-31T23%3A59%3A59Z`, answer: { accepted: 9, codes: [{ code: "JG1213", acts: 2 }], from: FROM, refused: 2, to: TO }, call: async (front) => (await front.actCounts(SIGNER, { from: FROM, to: TO })).codes[0]?.acts, read: 2 },
  { name: "exportDump", asked: 19n, target: `${BASE}/exports/12`, answer: { format: 1, statements: ["SELECT 1"], through: 12, wall: WALL }, call: async (front) => (await front.exportDump(SIGNER, 12n, {})).history === null, read: true },
  { name: "exportDump", asked: 19n, target: `${BASE}/exports/12?format=2`, answer: { format: 2, history: { blocks: [], heads: [], transactions: [] }, statements: [], through: 12, wall: WALL }, call: async (front) => (await front.exportDump(SIGNER, 12n, { format: 2 })).history?.blocks.length, read: 0 },
  { name: "deploys", asked: 16n, target: `${BASE}/deploys`, answer: { wall: WALL, deploys: [], retired: [] }, call: async (front) => (await front.deploys(SIGNER)).wall, read: WALL },
  { name: "telemetry", asked: 21n, target: `${BASE}/telemetry`, answer: { contract: 32, since: 1000, walls: [] }, call: async (front) => (await front.telemetry(SIGNER)).since, read: 1000n },
  { name: "agentKeys", asked: 34n, target: `${BASE}/agents/${SUBJECT}/keys`, answer: { agent: SUBJECT, grants: [{ held: true, node: MEASURE, operation: 13 }], keys: [] }, call: async (front) => (await front.agentKeys(SIGNER, SUBJECT)).grants[0]?.operation, read: 13 },
  { name: "unitNodes", asked: 24n, target: `${BASE}/units/${SUBJECT}/nodes`, answer: { unit: SUBJECT, nodes: [], next: "" }, call: async (front) => (await front.unitNodes(SIGNER, SUBJECT, {})).unit, read: SUBJECT },
  { name: "unitNodes", asked: 24n, target: `${BASE}/units/${SUBJECT}/nodes?limit=5&after=${MEASURE}`, answer: { unit: SUBJECT, nodes: [], next: "" }, call: async (front) => (await front.unitNodes(SIGNER, SUBJECT, { after: MEASURE, limit: 5 })).nodes.length, read: 0 },
  { name: "grants", asked: 25n, target: `${BASE}/grants?limit=100`, answer: { wall: WALL, grants: [{ grant: SUBJECT, open: true, operation: "read", scope: [] }], next: SUBJECT }, call: async (front) => (await front.grants(SIGNER, { limit: 100 })).next, read: SUBJECT },
  { name: "kindVersions", asked: 26n, target: `${BASE}/kinds/Car%2FVan/versions?after=1`, answer: { wall: WALL, kind: "Car/Van", versions: [], dependents: ["Fleet"], next: "" }, call: async (front) => (await front.kindVersions(SIGNER, "Car/Van", { after: "1" })).dependents[0], read: "Fleet" },
  { name: "statement", asked: 27n, target: `${BASE}/units/${SUBJECT}/statement?measure=${MEASURE}&from=2026-12-01T00%3A00%3A00Z&to=2026-12-31T23%3A59%3A59Z`, answer: { from: FROM, lines: [], measure: MEASURE, to: TO, unit: SUBJECT }, call: async (front) => (await front.statement(SIGNER, SUBJECT, { measure: MEASURE, from: FROM, to: TO })).measure, read: MEASURE },
  { name: "asOf", asked: 28n, target: `${BASE}/units/${SUBJECT}/as-of?at=2026-12-01T00%3A00%3A00Z`, answer: { ...STOOD, at: FROM }, call: async (front) => (await front.asOf(SIGNER, SUBJECT, FROM)).version, read: 2 },
  { name: "dated", asked: 29n, target: `${BASE}/units/${SUBJECT}/dated?date=2026-12-01T00%3A00%3A00Z`, answer: { ...STOOD, date: FROM, businessDate: 1000 }, call: async (front) => (await front.dated(SIGNER, SUBJECT, FROM)).businessDate, read: 1000n },
];

/** The hash the front checks: usage asks over the wall alone (`Asked::hash`), every other read over the request (`Asked::request`). */
function asks(each: Case, target: string): Uint8Array {
  const over = [field.text(READ_TAG), field.int(each.asked), field.id(WALL)];
  return leaf(Domain.Command, each.name === "usage" ? over : [...over, field.text("GET"), field.text(target), field.bytes(new Uint8Array(0))]);
}

/** Whether `proof` is the fixed key's signature, checked by node:crypto, over a claim of the fixed place that asks `hash`. */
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
  const publicKey = createPublicKey({ key: Buffer.concat([SPKI_PREFIX, KEY.publicBytes]), format: "der", type: "spki" });
  return verify(null, message(claim, parseId(proof.text("key"))), publicKey, fromBase64(proof.text("signature")));
}

interface Seen {
  readonly method: string;
  readonly target: string;
  readonly proof: Fields;
  readonly bodied: boolean;
}

/** Runs `call` against a fetch that answers `status` and `answer`, and gives what it read and the one request it sent. */
async function scripted<T>(status: number, answer: object, call: (front: Front) => Promise<T>): Promise<{ readonly seen: Seen; readonly result: T }> {
  const original = globalThis.fetch;
  const seen: Seen[] = [];
  globalThis.fetch = (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    const url = new URL(String(input));
    assert.ok(init !== undefined && init.method !== undefined, "the client names its method");
    const header = new Headers(init.headers).get(PROOF_HEADER);
    assert.ok(header !== null, "every wall read carries its proof");
    seen.push({ method: init.method, target: `${url.pathname}${url.search}`, proof: new Fields("proof", parseJson(header)), bodied: init.body !== undefined });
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

for (const each of CASES) {
  test(`${each.name} sends GET ${each.target.slice(BASE.length)} with its proof and reads the answer`, async () => {
    const { seen, result } = await scripted(200, each.answer, each.call);
    assert.equal(seen.method, "GET");
    assert.equal(seen.target, each.target);
    assert.equal(seen.bodied, false, "a GET sends no body");
    assert.ok(proves(seen.proof, asks(each, each.target)), "the proof signs the hash the front checks");
    assert.equal(proves(seen.proof, asks({ ...each, asked: each.asked + 1n }, each.target)), false, "the proof is of this read only");
    assert.equal(result, each.read);
  });

  test(`${each.name} (${each.target.slice(BASE.length)}) throws the front's refusal, and a WireError for an answer without its fields`, async () => {
    await assert.rejects(scripted(403, { code: "JG411" }, each.call), (failure: Error) => failure instanceof SregRefusal && failure.code === "JG411" && failure.status === 403);
    await assert.rejects(scripted(200, {}, each.call), WireError);
  });
}

test("each read's route and query names are the contract's", () => {
  const contract = new Fields("contract", parseJson(readFileSync(new URL("../../../../docs/contract.json", import.meta.url), "utf8")));
  const listed = contract.list("routes");
  const filters = new Map<string, readonly string[]>(Object.entries(WALL_READ_FILTERS));
  const names = new Set(CASES.map((each) => each.name));
  assert.equal(names.size, 13);
  for (const name of names) {
    const route = routes[name];
    const found = listed.filter((each) => each.text("method") === route.method && each.text("path") === route.path);
    assert.equal(found.length, 1, name);
    const shown = found[0];
    assert.ok(shown !== undefined);
    const held = filters.get(name);
    assert.equal(shown.has("query"), held !== undefined, `${name}: a query is sent when the contract names one`);
    if (held !== undefined) {
      const asked = shown.object("query");
      for (const pair of held) {
        assert.ok(asked.has(pair), `${name}: ${pair}`);
      }
      assert.equal(Object.keys(JSON.parse(JSON.stringify(asked.toJson()))).length, held.length, `${name}: every pair the contract names`);
    }
  }
});
