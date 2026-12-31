// A deploy's answer is told by its body, never by its status: the front answers a refused step under its code's own class status
// (crates/serve/src/deploy/route.rs), and a refusal of the request itself is the body with a `code` at its top.

import assert from "node:assert/strict";
import { test } from "node:test";
import { DeployAnswer, Front, issueId, Json, SregRefusal } from "../src/index.js";

const STATUSES: readonly number[] = [400, 403, 404, 409, 500];

/** What `Front.deploy` gives when the front answers `status` with `body`. */
async function deployed(status: number, body: { [key: string]: Json }): Promise<DeployAnswer> {
  const original = globalThis.fetch;
  globalThis.fetch = (async () => new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } })) as typeof fetch;
  const proof = { action: issueId(), agent: issueId(), id: issueId(), key: issueId(), origin: issueId(), signature: "" };
  try {
    return await new Front("http://front.test").deploy(issueId(), { definitions: "{}", environment: "sandbox", wall: issueId(), project_proof: proof, wall_proof: proof, acts: [] });
  } finally {
    globalThis.fetch = original;
  }
}

for (const status of STATUSES) {
  test(`a step refused under ${status} is read as the deploy's answer, with what was applied before it`, async () => {
    const [project, wall, unit, applied, transaction] = [issueId(), issueId(), issueId(), issueId(), issueId()];
    const refused = { wall, code: "JG0900", transaction, units: [unit] };
    const answer = await deployed(status, { project, wall, environment: "sandbox", applied: [{ wall, transaction: applied }], refused, sealing: [], next: [], done: false });
    assert.ok(answer.refusal.case === "refused", answer.refusal.case);
    assert.deepEqual([answer.refusal.code, answer.refusal.transaction, answer.refusal.units], ["JG0900", transaction, [unit]]);
    assert.deepEqual(answer.applied.map((each) => each.transaction), [applied]);
    assert.equal(answer.done, false);
  });

  test(`a body with a code at its top under ${status} is a refusal of the request`, async () => {
    await assert.rejects(deployed(status, { code: "JG0900", says: "the front refuses", next: "ask again" }), (failure: Error) =>
      failure instanceof SregRefusal && failure.code === "JG0900" && failure.status === status && failure.came.case === "front");
  });
}
