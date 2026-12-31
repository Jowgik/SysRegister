// The portal's orders on an organization's developers and on a product, an owner's and the administration's, against a scripted fetch: each
// method sends the method and path written here, which docs/contract.json lists once, a body of the contract's field names alone, and a
// proof over the hash the front reads (`request_hash`), written here field by field. No front, no network.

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
  SecretKey,
  ShownOnce,
  Signer,
  SregRefusal,
  utf8,
  WireError,
} from "../src/index.js";

const WALL = parseId("01950000-0000-7000-8000-000000000001");
const PRODUCT = parseId("01950000-0000-7000-8000-000000000002");
const ORGANIZATION = parseId("01950000-0000-7000-8000-000000000007");
const DEVELOPER = parseId("01950000-0000-7000-8000-000000000008");
const MEMBER = parseId("01950000-0000-7000-8000-000000000009");
const ADMIN = parseId("01950000-0000-7000-8000-00000000000a");
const PLACE: Place = {
  organization: WALL,
  origin: parseId("01950000-0000-7000-8000-000000000003"),
  keyId: parseId("01950000-0000-7000-8000-000000000004"),
  agent: parseId("01950000-0000-7000-8000-000000000005"),
  action: parseId("01950000-0000-7000-8000-000000000006"),
};
const KEY = OriginKey.fromSecret(new Uint8Array(32).fill(7));
const PORTAL = new Signer(KEY, PLACE);
const SPKI_PREFIX = Buffer.from("302a300506032b6570032100", "hex");
const JSON_HEADERS = { "content-type": "application/json" };
const OF_PRODUCT = `/v1/platform/products/${PRODUCT}`;

/** A secret in the front's layout: the seed, the project wall, the origin and the key id (crates/serve/src/keys.rs `Secret`). */
const SECRET = `sreg_secret_${Buffer.concat([Buffer.alloc(32, 7), ...[WALL, PLACE.origin, PLACE.keyId].map((id) => Buffer.from(id.replaceAll("-", ""), "hex"))]).toString("base64url")}`;
const KEY_WORDS = { developer: DEVELOPER, environment: "sandbox", key: PLACE.keyId, name: "n", reason: "r", role: "read", tag: "service" };
const STOPPED = { product: PRODUCT, state: "stopped" };
const ACTIVE = { product: PRODUCT, state: "active", keys: [{ ...KEY_WORDS, key_name: "sreg_key_test_a", secret: SECRET }] };
/** `ACTIVE` as the client reads it. */
const ACTIVE_READ = { product: PRODUCT, state: "active", keys: [{ ...KEY_WORDS, keyName: "sreg_key_test_a", secret: SecretKey.parse(SECRET), text: new ShownOnce(SECRET) }] };
const CLOSED = { product: PRODUCT, state: "closed" };
const INVITED = { developer: DEVELOPER, organization: ORGANIZATION, membership: MEMBER };
const RENAMED = { product: PRODUCT, name: "Shop" };
const ROLLED_BACK = { product: PRODUCT, moved: 3 };
const REMOVED = { product: PRODUCT, developer: MEMBER, state: "removed" };

const OWNER = { developer: DEVELOPER };
const ORDERED = { admin: ADMIN, reason: "a policy violation" };

/** One order: the route it is sent to, the path and the body written out, the front's answer, what the client reads it to, and the call. */
interface Case {
  readonly name: keyof typeof routes;
  readonly path: string;
  readonly body: object;
  readonly answer: object;
  readonly read: object;
  readonly call: (front: Front) => Promise<object>;
}

const CASES: readonly Case[] = [
  {
    name: "invitedDeveloper",
    path: `/v1/platform/organizations/${ORGANIZATION}/developers`,
    body: { account: "dev@example.test", developer: DEVELOPER },
    answer: INVITED,
    read: INVITED,
    call: (front) => front.inviteDeveloper(PORTAL, ORGANIZATION, { account: "dev@example.test", developer: DEVELOPER }),
  },
  { name: "renameProduct", path: `${OF_PRODUCT}/rename`, body: { ...OWNER, name: "Shop" }, answer: RENAMED, read: RENAMED, call: (front) => front.renameProduct(PORTAL, PRODUCT, { ...OWNER, name: "Shop" }) },
  { name: "stopProduct", path: `${OF_PRODUCT}/stop`, body: OWNER, answer: STOPPED, read: STOPPED, call: (front) => front.stopProduct(PORTAL, PRODUCT, OWNER) },
  { name: "restoreProduct", path: `${OF_PRODUCT}/restore`, body: OWNER, answer: ACTIVE, read: ACTIVE_READ, call: (front) => front.restoreProduct(PORTAL, PRODUCT, OWNER) },
  { name: "removeMember", path: `${OF_PRODUCT}/members/${MEMBER}/remove`, body: OWNER, answer: REMOVED, read: REMOVED, call: (front) => front.removeMember(PORTAL, PRODUCT, MEMBER, OWNER) },
  { name: "adminStopProduct", path: `${OF_PRODUCT}/admin/stop`, body: ORDERED, answer: STOPPED, read: STOPPED, call: (front) => front.adminStopProduct(PORTAL, PRODUCT, ORDERED) },
  { name: "adminRestoreProduct", path: `${OF_PRODUCT}/admin/restore`, body: ORDERED, answer: ACTIVE, read: ACTIVE_READ, call: (front) => front.adminRestoreProduct(PORTAL, PRODUCT, ORDERED) },
  { name: "adminDeleteProduct", path: `${OF_PRODUCT}/admin/delete`, body: ORDERED, answer: CLOSED, read: CLOSED, call: (front) => front.adminDeleteProduct(PORTAL, PRODUCT, ORDERED) },
  { name: "adminRollbackProduct", path: `${OF_PRODUCT}/admin/rollback`, body: ORDERED, answer: ROLLED_BACK, read: ROLLED_BACK, call: (front) => front.adminRollbackProduct(PORTAL, PRODUCT, ORDERED) },
];

interface Seen {
  readonly method: string;
  readonly target: string;
  readonly proof: Fields;
  readonly body: string;
}

/** Runs `check` on a client whose every request is answered `status` and `answer`, and gives the one request it sent. */
async function scripted(status: number, answer: object, check: (front: Front) => Promise<void>): Promise<Seen> {
  const original = globalThis.fetch;
  const seen: Seen[] = [];
  globalThis.fetch = (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    const url = new URL(String(input));
    assert.ok(init !== undefined && init.method !== undefined, "the client names its method");
    assert.ok(typeof init.body === "string", "the order carries a body of text");
    const header = new Headers(init.headers).get(PROOF_HEADER);
    assert.ok(header !== null, "the request carries its proof");
    seen.push({ method: init.method, target: `${url.pathname}${url.search}`, proof: new Fields("proof", parseJson(header)), body: init.body });
    return new Response(JSON.stringify(answer), { status, headers: JSON_HEADERS });
  }) as typeof fetch;
  try {
    await check(new Front("http://front.invalid"));
  } finally {
    globalThis.fetch = original;
  }
  const first = seen[0];
  assert.ok(first !== undefined && seen.length === 1, "one request");
  return first;
}

/** Whether the request's proof is the portal key's signature, checked by node:crypto, over `method`, `target` and `body`. */
function proves(proof: Fields, method: string, target: string, body: string): boolean {
  const claim: Claim = {
    organization: WALL,
    id: parseId(proof.text("id")),
    origin: PLACE.origin,
    agent: PLACE.agent,
    action: PLACE.action,
    payload: leaf(Domain.Command, [field.text("jowgik.front.platform.1"), field.text(method), field.text(target), field.bytes(utf8(body))]),
    custom: { case: "absent" },
  };
  const publicKey = createPublicKey({ key: Buffer.concat([SPKI_PREFIX, KEY.publicBytes]), format: "der", type: "spki" });
  return verify(null, message(claim, PLACE.keyId), publicKey, fromBase64(proof.text("signature")));
}

const CONTRACT = new Fields("contract", parseJson(readFileSync(new URL("../../../../docs/contract.json", import.meta.url), "utf8")));

for (const each of CASES) {
  test(`${each.name} sends its order to its route, signed whole, and reads the answer`, async () => {
    const seen = await scripted(200, each.answer, async (front) => assert.deepEqual(await each.call(front), each.read));
    assert.equal(seen.method, "POST");
    assert.equal(seen.target, each.path);
    assert.deepEqual(parseJson(seen.body), each.body);
    assert.ok(proves(seen.proof, "POST", each.path, seen.body));
    assert.equal(proves(seen.proof, "POST", `${each.path}/x`, seen.body), false, "another path");
    assert.equal(proves(seen.proof, "POST", each.path, "{}"), false, "another body");
  });

  test(`${each.name}'s route is the contract's, and its body and answer hold the contract's field names`, () => {
    const route = routes[each.name];
    const found = CONTRACT.list("routes").filter((listed) => listed.text("method") === route.method && listed.text("path") === route.path);
    const shown = found[0];
    assert.ok(shown !== undefined && found.length === 1, "the contract lists the route once");
    assert.deepEqual(Object.keys(each.body).sort(), Object.keys(Object(shown.object("body").toJson())).sort());
    assert.deepEqual(Object.keys(each.answer).sort(), Object.keys(Object(shown.object("answer").toJson())).sort());
  });

  test(`${each.name} throws the front's refusal with its code, and a WireError for an answer without its fields`, async () => {
    const refused = { code: "JG1576", says: "The developer does not own the product's organization.", next: "Ask its owner." };
    await scripted(409, refused, async (front) => {
      await assert.rejects(each.call(front), (thrown: Error) => thrown instanceof SregRefusal && thrown.code === "JG1576" && thrown.status === 409);
    });
    await scripted(200, {}, async (front) => {
      await assert.rejects(each.call(front), WireError);
    });
  });
}

test("a field the caller leaves out is left out of the body, never sent as null", async () => {
  const invited = await scripted(200, INVITED, async (front) => {
    await front.inviteDeveloper(PORTAL, ORGANIZATION, { account: "dev@example.test" });
  });
  assert.equal(invited.body, '{"account":"dev@example.test"}');
  const stopped = await scripted(200, STOPPED, async (front) => {
    await front.adminStopProduct(PORTAL, PRODUCT, { reason: "r" });
  });
  assert.equal(stopped.body, '{"reason":"r"}');
});
