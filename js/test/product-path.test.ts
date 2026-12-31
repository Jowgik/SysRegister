// A wall's path under its product (contract 28): once the key's place names the product, every call of the wall goes to
// `/v1/products/{product}/walls/{wall}/...` with the product in `x-sreg-product`; a place that names none, as a front of contract 27
// answers, leaves the wall on the path that contract gave it, with no such header.

import assert from "node:assert/strict";
import { test } from "node:test";
import { Id, idBytes, issueId, KeyFile, keyNameOf, SECRET_PREFIX, sreg, toBase64 } from "../src/index.js";
import { pathOf, PRODUCT_HEADER, productHeader, routes } from "../src/wire.js";

interface Seen {
  readonly path: string;
  readonly product: string | null;
}

/** The read a client sends to a front whose place answer holds `named` beside what contract 27 answers. */
async function readThrough(wall: Id, named: { readonly product?: Id }): Promise<Seen> {
  const file = await KeyFile.made();
  const project = issueId();
  const unit = issueId();
  const secretBytes = Uint8Array.from([...file.key.exportSecret(), ...idBytes(project), ...idBytes(file.origin), ...idBytes(file.id)]);
  const secretKey = `${SECRET_PREFIX}${toBase64(secretBytes).split("+").join("-").split("/").join("_").split("=").join("")}`;
  const place = {
    key: file.id,
    name: "dev service",
    key_name: keyNameOf("sandbox", file.id),
    reason: "a test key",
    developer: issueId(),
    tag: "service",
    role: "read-write",
    environment: "sandbox",
    origin: file.origin,
    project: { wall: project, agent: issueId() },
    environment_wall: { wall, agent: issueId() },
    ...named,
  };
  const seen: Seen[] = [];
  globalThis.fetch = (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    const url = new URL(String(input));
    seen.push({ path: url.pathname, product: new Headers(init?.headers).get(PRODUCT_HEADER) });
    const answer = url.pathname === `/v1/keys/${file.id}/place` ? place : { unit, facts: [] };
    return new Response(JSON.stringify(answer), { status: 200, headers: { "content-type": "application/json" } });
  }) as typeof fetch;
  await sreg({ url: "http://front.test", secretKey }).facts(unit);
  const [asked, read] = seen;
  if (asked === undefined || read === undefined || seen.length !== 2) {
    throw new Error(`want the place and the read, got ${JSON.stringify(seen)}`);
  }
  assert.equal(asked.product, null, "the place read names no product");
  return read;
}

test("a wall whose place names its product is asked for under the product and names it in the header", async () => {
  const [wall, product] = [issueId(), issueId()];
  assert.deepEqual(await readThrough(wall, { product }), { path: `/v1/products/${product}/walls/${wall}/reads`, product });
});

test("a wall whose place names no product is asked for by contract 27's path with no header", async () => {
  const wall = issueId();
  assert.deepEqual(await readThrough(wall, {}), { path: `/v1/walls/${wall}/reads`, product: null });
});

test("the header names the product of a wall path alone", () => {
  assert.deepEqual(productHeader(pathOf(routes.heads, { product: "p", wall: "w", number: "7" })), { [PRODUCT_HEADER]: "p" });
  assert.deepEqual(productHeader(pathOf(routes.heads, { wall: "w", number: "7" })), {});
  assert.deepEqual(productHeader(pathOf(routes.creation, { wall: "w" })), {});
  assert.deepEqual(productHeader(pathOf(routes.members, { product: "p" })), {});
});
