// The joined contract 32 hands in the TypeScript SDK: an applied answer's first marker, key creation carrying its metadata,
// and erasure bodies carrying the developer's confirmations.

import assert from "node:assert/strict";
import { test } from "node:test";
import {
  attributeOf,
  erasuresOf,
  Fields,
  Front,
  idBytes,
  issueId,
  KeyFile,
  parseId,
  SECRET_PREFIX,
  Signer,
  SregRefusal,
  toBase64,
} from "../src/index.js";

test("newKey posts the key metadata on the product's keys route and reads the issued key with it", async () => {
  const file = await KeyFile.made();
  const ids = { organization: issueId(), origin: file.origin, keyId: file.id, agent: issueId(), action: issueId() };
  const portal = new Signer(file.key, ids);
  const product = issueId();
  const developer = issueId();
  const key = issueId();
  const bytes = Uint8Array.from([...file.key.exportSecret(), ...idBytes(product), ...idBytes(file.origin), ...idBytes(key)]);
  const secret = `${SECRET_PREFIX}${toBase64(bytes).split("+").join("-").split("/").join("_").split("=").join("")}`;
  const seen: { method: string; path: string; body: Fields | null } = { method: "", path: "", body: null };
  const original = globalThis.fetch;
  globalThis.fetch = (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    const url = new URL(String(input));
    seen.method = init?.method === undefined ? "GET" : init.method;
    seen.path = url.pathname;
    seen.body = new Fields("body", JSON.parse(String(init?.body)));
    return new Response(
      JSON.stringify({
        key,
        name: "sandbox service",
        key_name: "sreg_key_test_abcdefghijklmnopqrstuvwx",
        reason: "a test key",
        developer,
        tag: "service",
        role: "read-write",
        environment: "sandbox",
        secret,
      }),
      { status: 200, headers: { "content-type": "application/json" } },
    );
  }) as typeof fetch;
  try {
    const issued = await new Front("http://front.test").newKey(portal, product, {
      developer,
      environment: "sandbox",
      name: "sandbox service",
      reason: "a test key",
      tag: "service",
      role: "read-write",
    });
    assert.equal(seen.method, "POST");
    assert.equal(seen.path, `/v1/platform/products/${product}/keys`);
    assert.deepEqual(seen.body?.toJson(), {
      developer,
      environment: "sandbox",
      name: "sandbox service",
      reason: "a test key",
      tag: "service",
      role: "read-write",
    });
    assert.equal(issued.key, key);
    assert.equal(issued.name, "sandbox service");
    assert.equal(issued.keyName, "sreg_key_test_abcdefghijklmnopqrstuvwx");
    assert.equal(issued.reason, "a test key");
    assert.equal(issued.developer, developer);
    assert.equal(issued.tag, "service");
    assert.equal(issued.role, "read-write");
    assert.equal(issued.environment, "sandbox");
  } finally {
    globalThis.fetch = original;
  }
});

test("an applied act answer carries its first marker and an older answer without it reads null", async () => {
  const original = globalThis.fetch;
  const transaction = issueId();
  const command = { bytes: new Uint8Array(), transaction: issueId(), operation: null, operations: [] };
  try {
    for (const [answer, wanted] of [
      [{ outcome: "applied", transaction, time: 9, units: [], started: [], first: true }, true],
      [{ outcome: "applied", transaction, time: 9, units: [], started: [] }, null],
    ] as const) {
      globalThis.fetch = (async () => new Response(JSON.stringify(answer), { status: 200, headers: { "content-type": "application/json" } })) as typeof fetch;
      const applied = await new Front("http://front.test").act(issueId(), command);
      assert.equal(applied.first, wanted);
    }
  } finally {
    globalThis.fetch = original;
  }
});

test("a repeated refusal carries its first marker and attempt history on the SregRefusal", async () => {
  const original = globalThis.fetch;
  const transaction = issueId();
  const actor = issueId();
  try {
    globalThis.fetch = (async () =>
      new Response(
        JSON.stringify({
          outcome: "repeated",
          code: "JG1259",
          says: "a unit breaks the version",
          next: "change the unit",
          transaction,
          time: 9,
          first: false,
          count: 3,
          firstTime: 5,
          lastTime: 12,
          actor,
          units: [],
          suggestions: [],
        }),
        { status: 409, headers: { "content-type": "application/json" } },
      )) as typeof fetch;
    await assert.rejects(new Front("http://front.test").act(issueId(), { bytes: new Uint8Array(), transaction: issueId(), operation: null, operations: [] }), (failure: Error) => {
      assert.ok(failure instanceof SregRefusal);
      assert.equal(failure.first, false);
      assert.deepEqual(failure.history, { count: 3, firstTime: 5n, lastTime: 12n, actor });
      return true;
    });
  } finally {
    globalThis.fetch = original;
  }
});

test("the erasure body helper carries the developer's confirmations", () => {
  const project = issueId();
  const unit = issueId();
  const body = erasuresOf(project, [{ unit, facts: ["email"], confirmations: ["I understand the value is destroyed"] }]);
  assert.deepEqual(body, [{ unit, facts: [attributeOf(project, "email")], confirmations: ["I understand the value is destroyed"] }]);
  assert.equal(parseId(unit), unit);
});
