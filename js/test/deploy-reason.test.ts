// The developer states why a deploy changes the definitions (design.md 4.7): the act that moves the end of a deprecated kind is signed with
// the deploy's reason, every call of a deploy carries it, and the deploys list shows each update with its tag and its reason.

import assert from "node:assert/strict";
import { createServer } from "node:http";
import { test } from "node:test";
import { deployListOf, Fields, fromBase64, issueId, KeyFile, keyNameOf, KindUpdate, parseJson, SECRET_PREFIX, sreg, toBase64, idBytes } from "../src/index.js";

const DEFINITIONS = `{"kinds":[{"name":"Note","atom":"entity","access":"open","state":"status","first":"draft","steps":[],"facts":[
  {"name":"status","sensitive":false,"required":true,"limits":{"type":"text","shortest":1,"longest":40,"format":["letter"],"choices":{"only":["draft","published"]}}}]}]}`;

const WHY = "nobody writes memos";

function updates(shown: readonly object[] | null): readonly KindUpdate[] | null | undefined {
  const row = { transaction: issueId(), at: "2026-12-29T05:00:00Z", agent: issueId(), outcome: "applied", code: null, says: null, next: null, ...(shown === null ? {} : { updates: shown }) };
  return deployListOf(new Fields("a deploys list", parseJson(JSON.stringify({ wall: issueId(), deploys: [row] })))).deploys[0]?.updates;
}

test("every call of a deploy carries its reason and the moved end is signed with it", async () => {
  const file = await KeyFile.made();
  const [project, wall] = [issueId(), issueId()];
  const bytes = Uint8Array.from([...file.key.exportSecret(), ...idBytes(project), ...idBytes(file.origin), ...idBytes(file.id)]);
  const secretKey = `${SECRET_PREFIX}${toBase64(bytes).split("+").join("-").split("/").join("_").split("=").join("")}`;
  const place = { key: file.id, name: "dev service",
    key_name: keyNameOf("sandbox", file.id),
    reason: "a test key",
    developer: issueId(),
    tag: "service",
    role: "read-write", environment: "sandbox", origin: file.origin, project: { wall: project, agent: issueId() }, environment_wall: { wall, agent: issueId() } };
  const bodies: Fields[] = [];
  const server = createServer((request, out) => {
    const chunks: Buffer[] = [];
    request.on("data", (chunk: Buffer) => chunks.push(chunk));
    request.on("end", () => {
      out.writeHead(200, { "content-type": "application/json" });
      if (request.method === "GET") {
        out.end(JSON.stringify(place));
        return;
      }
      bodies.push(new Fields("a deploy call", parseJson(Buffer.concat(chunks).toString("utf8"))));
      const ending = [{ kind: "Memo", life: "deprecated", ends: bodies.length === 1 ? 5 : 9 }];
      out.end(JSON.stringify({ project, wall, environment: "sandbox", applied: [], sealing: [], next: [], done: true, kind_ends: { left_out: [], ending } }));
    });
  });
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
  try {
    const address = server.address();
    assert.ok(address !== null && typeof address === "object");
    const outcome = await sreg({ url: `http://127.0.0.1:${address.port}`, secretKey }).deploy(DEFINITIONS, "sandbox", WHY, { ends: { Memo: 9n } });
    assert.equal(outcome.case, "done");
  } finally {
    await new Promise<void>((done) => server.close(() => done()));
  }
  assert.deepEqual(bodies.map((each) => each.text("reason")), [WHY, WHY]);
  const second = bodies[1];
  assert.ok(second !== undefined);
  const [act] = second.list("acts");
  assert.ok(act !== undefined && Buffer.from(fromBase64(act.text("command"))).includes(WHY));
});

test("the deploys list shows each update with its tag and its reason", () => {
  assert.deepEqual(updates([{ tag: "rollback", kind: "Memo", version: 3, restores: 1, reason: WHY }]), [{ tag: "rollback", kind: "Memo", version: 3, restores: 1, ends: null, reason: WHY }]);
  assert.deepEqual(updates([{ tag: "deprecated", kind: "Memo", reason: null }]), [{ tag: "deprecated", kind: "Memo", version: null, restores: null, ends: null, reason: null }]);
  assert.equal(updates(null), null);
  assert.throws(() => updates([{ tag: "undone", kind: "Memo", reason: WHY }]));
});
