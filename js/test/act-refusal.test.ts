// An act's refused answer as the SDK gives it (contract 31; ADR 0005 section 5: "words and next step per code"), against a scripted fetch:
// the refusal carries the front's words, units and suggestions, a code whose unit writes no words carries none, and an answer of contract
// 30, which names none of them, is read as before with nothing filled in.

import assert from "node:assert/strict";
import { test } from "node:test";
import { actAnswerOf, creationAnswerOf, Fields, Front, issueId, Json, moveRefusedOf, SregRefusal, WireError } from "../src/index.js";

/** What a client raises when the front answers `status` with `answer`. */
async function raised(status: number, answer: { [key: string]: Json }): Promise<Error> {
  const original = globalThis.fetch;
  globalThis.fetch = (async () => new Response(JSON.stringify(answer), { status, headers: { "content-type": "application/json" } })) as typeof fetch;
  try {
    return await new Front("http://front.test").contract().then(
      () => new Error("answered"),
      (failure: Error) => failure,
    );
  } finally {
    globalThis.fetch = original;
  }
}

async function refusal(status: number, answer: { [key: string]: Json }): Promise<SregRefusal> {
  const failure = await raised(status, answer);
  if (!(failure instanceof SregRefusal)) {
    throw failure;
  }
  return failure;
}

const WORDS = { says: "a unit breaks the version", next: "change the unit" };

test("a refused act and its repeat carry the words, the units and the suggestions the front answers", async () => {
  const [transaction, unit] = [issueId(), issueId()];
  const answer = { code: "JG1259", ...WORDS, transaction, time: 9, units: [unit], suggestions: [{ unit, says: "change its state" }] };
  const refused = await refusal(409, { outcome: "refused", ...answer });
  assert.deepEqual(refused.came, { case: "refused", transaction, time: 9n });
  const repeated = await refusal(409, { outcome: "repeated", ...answer });
  assert.deepEqual(repeated.came, { case: "repeated", first: transaction, time: 9n });
  for (const each of [refused, repeated]) {
    assert.equal(each.code, "JG1259");
    assert.deepEqual(each.words, WORDS);
    assert.deepEqual(each.units, [unit]);
    assert.deepEqual(each.suggestions, [{ unit, says: "change its state" }]);
  }
});

test("an unproven act carries its words and names no unit", async () => {
  const unproven = await refusal(403, { outcome: "unproven", code: "JG411", ...WORDS, units: [], suggestions: [] });
  assert.deepEqual([unproven.came, unproven.words, unproven.units, unproven.suggestions], [{ case: "unproven" }, WORDS, null, null]);
});

test("a code whose unit writes no words, and an answer of contract 30, carry none", async () => {
  const transaction = issueId();
  const wordless = await refusal(409, { outcome: "refused", code: "JG600", says: null, next: null, transaction, time: 9, units: [], suggestions: [] });
  assert.deepEqual([wordless.words, wordless.units, wordless.suggestions], [null, [], []]);
  const older = await refusal(409, { outcome: "refused", code: "JG1259", transaction, time: 9 });
  assert.deepEqual([older.words, older.units, older.suggestions], [null, null, null]);
});

test("a refused answer with no transaction, or a suggestion of another shape, is a wire error naming the field", async () => {
  const lacking = await raised(409, { outcome: "refused", code: "JG1259" });
  assert.ok(lacking instanceof WireError && lacking.message.includes("transaction"), String(lacking));
  const shapeless = await raised(409, { outcome: "refused", code: "JG1259", transaction: issueId(), time: 9, suggestions: [{ unit: issueId() }] });
  assert.ok(shapeless instanceof WireError && shapeless.message.includes("says"), String(shapeless));
  const applied = await raised(409, { outcome: "applied", transaction: issueId(), time: 9 });
  assert.ok(applied instanceof WireError && applied.message.includes("none the front names"), String(applied));
});

test("the applied, founding and deploy answers are read by the decoders the contract makes", () => {
  const [transaction, unit, wall] = [issueId(), issueId(), issueId()];
  const none = { code: null, says: null, next: null, suggestions: [] };
  const applied = { outcome: "applied", transaction, time: 9, units: [unit], started: [unit], first: true, ...none };
  assert.deepEqual(actAnswerOf(new Fields("an act", applied)), { case: "applied", transaction, time: 9n, units: [unit], started: [unit], first: true });
  const founded = creationAnswerOf(new Fields("a founding", { ...applied, key: "the key's name" }));
  assert.deepEqual([founded.outcome, founded.key, founded.transaction, founded.code], ["applied", "the key's name", transaction, null]);
  const moved = moveRefusedOf(new Fields("a refused move", { wall, code: "JG1259", transaction, units: [unit], ...WORDS, suggestions: [{ unit, says: "change its state" }] }));
  assert.deepEqual([moved.says, moved.next, moved.suggestions], [WORDS.says, WORDS.next, [{ unit, says: "change its state" }]]);
});
