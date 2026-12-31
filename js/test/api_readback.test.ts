// The API and readback root fixes: a start reads its unit from the act answer with no unit list, a deploy declaration states
// each fact's name, and validation runs the engine's one definitions compiler through the deploy route with no acts.

import assert from "node:assert/strict";
import { test } from "node:test";
import {
  attributeOf,
  FactDeclaration,
  Fields,
  Id,
  idBytes,
  issueId,
  KeyFile,
  keyNameOf,
  parseJson,
  SECRET_PREFIX,
  sreg,
  SregRefusal,
  stepCommand,
  toBase64,
  Target,
  compileDefinitions,
} from "../src/index.js";
import { Signer } from "../src/claim.js";
import { OriginKey } from "../src/key.js";

const DEFINITIONS = `{"kinds":[{"name":"Note","atom":"entity","access":"open","state":"status","first":"draft","steps":[],"facts":[
  {"name":"status","sensitive":false,"required":true,"limits":{"type":"text","shortest":1,"longest":40,"format":["letter"],"choices":{"only":["draft","published"]}}},
  {"name":"price","sensitive":false,"required":false,"limits":{"type":"amount","least":0,"most":100000}}]}]}`;

interface Developer {
  readonly file: KeyFile;
  readonly project: Id;
  readonly wall: Id;
  readonly text: string;
  readonly place: string;
}

async function developer(environment: Target): Promise<Developer> {
  const file = await KeyFile.made();
  const [project, wall] = [issueId(), issueId()];
  const bytes = Uint8Array.from([...file.key.exportSecret(), ...idBytes(project), ...idBytes(file.origin), ...idBytes(file.id)]);
  const text = `${SECRET_PREFIX}${toBase64(bytes).split("+").join("-").split("/").join("_").split("=").join("")}`;
  const place = JSON.stringify({
    key: file.id,
    name: "dev service",
    key_name: keyNameOf(environment, file.id),
    reason: "a test key",
    developer: issueId(),
    tag: "service",
    role: "read-write",
    environment,
    origin: file.origin,
    project: { wall: project, agent: issueId() },
    environment_wall: { wall, agent: issueId() },
  });
  return { file, project, wall, text, place };
}

interface Seen {
  readonly method: string;
  readonly path: string;
  readonly body: string;
}

test("a deploy declare_facts step states each fact name in the declaration bytes", () => {
  const project = issueId();
  const defined = compileDefinitions(project, DEFINITIONS);
  const declaration = defined.declarations[0];
  assert.notEqual(declaration, undefined);
  if (declaration === undefined) {
    return;
  }
  const signer = new Signer(OriginKey.fromSecret(new Uint8Array(32).fill(1)), { organization: project, origin: issueId(), keyId: issueId(), agent: issueId(), action: issueId() });
  const signed = stepCommand({ case: "declare_facts", wall: project, project, reason: "declare_facts for the test", attributes: [attributeOf(project, "status")] }, signer, defined);
  const stored = Buffer.from(signed.bytes);
  assert.ok(stored.includes(Buffer.from("status")), "the declaration names the fact");
  const unnamed: FactDeclaration = { attribute: declaration.attribute, limits: declaration.limits, need: declaration.need };
  assert.equal(unnamed.name, undefined);
});

test("validateDefinitions uses the deploy route with no acts and returns the compiled definitions or the engine refusal", async () => {
  const dev = await developer("sandbox");
  const calls: Seen[] = [];
  const original = globalThis.fetch;
  let refuse = false;
  globalThis.fetch = (async (url: string | URL | Request, init?: RequestInit) => {
    const target = String(url);
    const path = target.replace("http://example.invalid", "");
    const body = typeof init?.body === "string" ? init.body : "";
    calls.push({ method: init?.method === undefined ? "" : init.method, path, body });
    if (init?.method === "GET" && path === `/v1/keys/${dev.file.id}/place`) {
      return new Response(dev.place, { status: 200 });
    }
    if (refuse) {
      return new Response(JSON.stringify({ code: "JG1281", says: "A step names a unit no earlier step makes.", next: "Name a unit parameter.", line: 4, field: "kinds.Book.steps" }), { status: 400 });
    }
    return new Response(JSON.stringify({ project: dev.project, wall: dev.wall, environment: "sandbox", applied: [], sealing: [], next: [], done: false }), { status: 200 });
  }) as typeof fetch;
  try {
    const db = sreg({ url: "http://example.invalid", secretKey: dev.text });
    const defined = await db.validateDefinitions(DEFINITIONS);
    assert.deepEqual(defined.kinds.map((kind) => kind.name), ["Note"]);
    const deploy = calls.find((each) => each.path === `/v1/walls/${dev.project}/deploy`);
    assert.notEqual(deploy, undefined);
    if (deploy !== undefined) {
      const body = new Fields("a deploy body", parseJson(deploy.body));
      assert.equal(body.text("definitions"), DEFINITIONS);
      assert.deepEqual(body.list("acts").map((each) => each.toJson()), []);
      assert.equal(body.boolean("ends_kinds"), false);
    }
    refuse = true;
    await assert.rejects(
      sreg({ url: "http://example.invalid", secretKey: dev.text }).validateDefinitions(DEFINITIONS),
      (failure: Error) => failure instanceof SregRefusal && failure.code === "JG1281" && failure.place.case === "at" && failure.place.line === 4 && failure.place.field === "kinds.Book.steps",
    );
  } finally {
    globalThis.fetch = original;
  }
});
