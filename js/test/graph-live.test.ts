// The graph read and a product's live organization, the last two routes of contract 32 to get a sender: each sends its body as written, with
// a proof over the hash the front reads (`Asked::request` with Graph's number 36, crates/contract/src/wire/asked/mod.rs; `request_hash`),
// written here field by field, and reads its answer whole. The one request of each call is read back by a scripted fetch: no front, no
// network. The last test holds every route of the contract to a sender of the client.

import assert from "node:assert/strict";
import { createPublicKey, verify } from "node:crypto";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { Claim, Domain, field, Fields, Front, fromBase64, GraphQuery, Json, leaf, message, OriginKey, parseId, parseJson, Place, PROOF_HEADER, routes, Signer, SregRefusal, toBase64, utf8, WireError } from "../src/index.js";

const WALL = parseId("01950000-0000-7000-8000-000000000001");
const UNIT = parseId("01950000-0000-7000-8000-000000000002");
const PLACE: Place = {
  organization: WALL,
  origin: parseId("01950000-0000-7000-8000-000000000003"),
  keyId: parseId("01950000-0000-7000-8000-000000000004"),
  agent: parseId("01950000-0000-7000-8000-000000000005"),
  action: parseId("01950000-0000-7000-8000-000000000006"),
};
const TITLE = parseId("01950000-0000-7000-8000-000000000007");
const NODE = parseId("01950000-0000-7000-8000-000000000008");
const TRANSACTION = parseId("01950000-0000-7000-8000-000000000009");
const PRODUCT = parseId("01950000-0000-7000-8000-00000000000a");
const DEVELOPER = parseId("01950000-0000-7000-8000-00000000000b");
const KEY = OriginKey.fromSecret(new Uint8Array(32).fill(7));
const SIGNER = new Signer(KEY, PLACE);
const SPKI_PREFIX = Buffer.from("302a300506032b6570032100", "hex");
const GRAPH = `/v1/walls/${WALL}/graph`;

interface Seen {
  readonly method: string;
  readonly target: string;
  readonly proof: Fields;
  readonly body: string;
}

/** Runs `call` against a fetch that answers `status` and `answer`, and gives the one request sent with what the call gave. */
async function scripted<T>(status: number, answer: Json, call: (front: Front) => Promise<T>): Promise<{ readonly seen: Seen; readonly result: T }> {
  const original = globalThis.fetch;
  const seen: Seen[] = [];
  globalThis.fetch = (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    const url = new URL(String(input));
    assert.ok(init !== undefined && init.method !== undefined && typeof init.body === "string", "the client names its method and sends text");
    const header = new Headers(init.headers).get(PROOF_HEADER);
    assert.ok(header !== null, "the request carries its proof");
    seen.push({ method: init.method, target: `${url.pathname}${url.search}`, proof: new Fields("proof", parseJson(header)), body: init.body });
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

/** Whether `proof` is the key's signature, checked by node:crypto, over a claim of the fixed place that asks `payload`. */
function proves(proof: Fields, payload: Uint8Array): boolean {
  const claim: Claim = { organization: WALL, id: parseId(proof.text("id")), origin: PLACE.origin, agent: PLACE.agent, action: PLACE.action, payload, custom: { case: "absent" } };
  const publicKey = createPublicKey({ key: Buffer.concat([SPKI_PREFIX, KEY.publicBytes]), format: "der", type: "spki" });
  return verify(null, message(claim, PLACE.keyId), publicKey, fromBase64(proof.text("signature")));
}

/** `Asked::request` for a POST of `body` to the graph route, asking the number `asked`. */
function graphHash(asked: bigint, body: string): Uint8Array {
  return leaf(Domain.Command, [field.text("jowgik.front.read.1"), field.int(asked), field.id(WALL), field.text("POST"), field.text(GRAPH), field.bytes(utf8(body))]);
}

const QUERY: GraphQuery = {
  by: "unit",
  unit: UNIT,
  kind: "Item",
  facts: [TITLE],
  hops: [
    { hop: "nodes", kind: "Order", limit: 10, hops: [{ hop: "members", kind: "Item", limit: 50, after: UNIT, facts: [], hops: [] }, { hop: "inner", kind: "Batch", limit: 1, hops: [] }] },
    { hop: "versions", limit: 5, after: 2 },
    { hop: "asOf", at: 1_700_000_000_000_000 },
  ],
};

const FACT = { name: "title", attribute: TITLE, line: 1, value_type: 4, value: toBase64(utf8("Lamp")), stance: 1 };
const FACT_READ = { name: "title", attribute: TITLE, line: 1, value: { type: "text", text: "Lamp" }, stance: "assert" };
const STOOD = { at: "2026-12-01T00:00:00Z", facts: [], holdings: [], stood: false, transaction: null, unit: UNIT, version: null };
const ROOT_UNIT = {
  unit: UNIT,
  kind: "Item",
  kind_version: 3,
  facts: [FACT],
  hops: [
    {
      hop: "nodes",
      nodes: [{ node: NODE, kind: "Order", kind_version: 2, hops: [{ hop: "members", members: [{ unit: UNIT, kind: "Item", kind_version: 3, facts: [], hops: [] }], next: UNIT }, { hop: "inner", nodes: [], next: null }] }],
      next: null,
    },
    { hop: "versions", versions: [{ version: 3, transaction: TRANSACTION, time: 9, facts: [FACT] }], next: 3 },
    { hop: "asOf", stood: STOOD },
  ],
};

test("a graph read sends its tree as written, signed whole under its own number, and reads every hop", async () => {
  const { seen, result } = await scripted(200, { root: { by: "unit", unit: ROOT_UNIT }, most_rows: 517 }, (front) => front.graph(SIGNER, QUERY));
  assert.equal(seen.method, "POST");
  assert.equal(seen.target, GRAPH);
  assert.equal(seen.body, JSON.stringify(QUERY));
  assert.ok(proves(seen.proof, graphHash(36n, seen.body)));
  assert.equal(proves(seen.proof, graphHash(35n, seen.body)), false, "another number");
  assert.equal(proves(seen.proof, graphHash(36n, "{}")), false, "another body");
  assert.deepEqual(result, {
    root: {
      by: "unit",
      unit: {
        unit: UNIT,
        kind: "Item",
        kindVersion: 3,
        facts: [FACT_READ],
        hops: [
          {
            hop: "nodes",
            nodes: [{ node: NODE, kind: "Order", kindVersion: 2, hops: [{ hop: "members", members: [{ unit: UNIT, kind: "Item", kindVersion: 3, facts: [], hops: [] }], next: UNIT }, { hop: "inner", nodes: [], next: null }] }],
            next: null,
          },
          { hop: "versions", versions: [{ version: 3, transaction: TRANSACTION, time: 9n, facts: [FACT_READ] }], next: 3 },
          { hop: "asOf", stood: STOOD },
        ],
      },
    },
    mostRows: 517,
  });
});

test("a graph read that starts at a kind or a node reads its own root", async () => {
  const kind = await scripted(200, { root: { by: "kind", units: [], next: UNIT }, most_rows: 2 }, (front) => front.graph(SIGNER, { by: "kind", kind: "Item", limit: 2, facts: [], hops: [] }));
  assert.deepEqual(kind.result, { root: { by: "kind", units: [], next: UNIT }, mostRows: 2 });
  const node = await scripted(200, { root: { by: "node", node: { node: NODE, kind: "Order", kind_version: 2, hops: [] } }, most_rows: 1 }, (front) => front.graph(SIGNER, { by: "node", node: NODE, kind: "Order", hops: [] }));
  assert.deepEqual(node.result, { root: { by: "node", node: { node: NODE, kind: "Order", kindVersion: 2, hops: [] } }, mostRows: 1 });
});

test("a graph answer with an unnamed root or hop, or a field left out, is a wire error, and a refusal keeps its code", async () => {
  const answers: readonly Json[] = [
    {},
    { root: { by: "edge" }, most_rows: 1 },
    { root: { by: "kind", units: [] }, most_rows: 1 },
    { root: { by: "node", node: { node: NODE, kind: "Order", kind_version: 2, hops: [{ hop: "nodes", nodes: [], next: null }] } }, most_rows: 1 },
  ];
  for (const answer of answers) {
    await assert.rejects(scripted(200, answer, (front) => front.graph(SIGNER, QUERY)), WireError, JSON.stringify(answer));
  }
  await assert.rejects(
    scripted(400, { code: "JG1636", says: "over the ceiling", next: "ask fewer rows" }, (front) => front.graph(SIGNER, QUERY)),
    (raised) => raised instanceof SregRefusal && raised.code === "JG1636",
  );
});

test("a product's live organization is added on the portal's order over its body, and its answer read", async () => {
  const target = `/v1/platform/products/${PRODUCT}/live`;
  const answer = { product: PRODUCT, live_wall: WALL, founding: TRANSACTION };
  const { seen, result } = await scripted(200, answer, (front) => front.addLive(SIGNER, PRODUCT, { developer: DEVELOPER, live: { wall: WALL } }));
  assert.equal(seen.method, "POST");
  assert.equal(seen.target, target);
  assert.deepEqual(parseJson(seen.body), { developer: DEVELOPER, live: { wall: WALL } });
  const payload = (body: string): Uint8Array => leaf(Domain.Command, [field.text("jowgik.front.platform.1"), field.text("POST"), field.text(target), field.bytes(utf8(body))]);
  assert.ok(proves(seen.proof, payload(seen.body)));
  assert.equal(proves(seen.proof, payload("{}")), false, "another body");
  assert.deepEqual(result, { product: PRODUCT, liveOrganization: WALL, creation: TRANSACTION });
  await assert.rejects(scripted(200, { product: PRODUCT }, (front) => front.addLive(SIGNER, PRODUCT, { developer: DEVELOPER, live: { wall: WALL } })), WireError);
});

test("every route of the contract is named by a sender of the client", () => {
  const source = ["client.ts", "reads_wall.ts"].map((name) => readFileSync(new URL(`../../src/${name}`, import.meta.url), "utf8")).join("\n");
  const unsent = Object.keys(routes).filter((name) => !source.includes(`routes.${name},`) && !source.includes(`routes.${name};`) && !source.includes(`#read("${name}"`));
  assert.deepEqual(unsent, []);
});
