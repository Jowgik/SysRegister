// A deploy whose file leaves a kind out deprecates it, puts back one the file holds again, and moves the end of a deprecated kind (design.md
// 4.7): every call says the caller signs those steps, each act is the operation Declare over the engine's own attributes, and the outcome
// names each kind that ends with its end.

import assert from "node:assert/strict";
import { createServer } from "node:http";
import { test } from "node:test";
import {
  called,
  Code,
  deployAnswerOf,
  DeployOptions,
  DeployOutcome,
  emptyContent,
  encodeValue,
  endDate,
  endFacts,
  ENDING,
  Fields,
  fromBase64,
  Id,
  idBytes,
  issueId,
  KeyFile,
  KindEndNotATime,
  keyNameOf,
  Operation,
  parseJson,
  SECRET_PREFIX,
  sreg,
  toBase64,
  value,
  WireError,
} from "../src/index.js";

const DEFINITIONS = `{"kinds":[{"name":"Note","atom":"entity","access":"open","state":"status","first":"draft","steps":[],"facts":[
  {"name":"status","sensitive":false,"required":true,"limits":{"type":"text","shortest":1,"longest":40,"format":["letter"],"choices":{"only":["draft","published"]}}}]}]}`;

const END = new Date("2027-03-29T00:00:00Z");
const LATER = new Date("2027-06-30T06:00:00Z");
const micros = (at: Date): bigint => BigInt(at.getTime()) * 1000n;

interface Scripted {
  readonly status: number;
  readonly parts: object;
}

interface Ran {
  readonly outcome: DeployOutcome;
  /** Each deploy call's body. */
  readonly bodies: readonly Fields[];
  readonly wall: Id;
}

/** A deploy under `options` against a front that answers the n-th deploy call with the n-th of what `script` makes for its two walls. */
async function deployed(script: (project: Id, wall: Id) => readonly Scripted[], options: DeployOptions = {}): Promise<Ran> {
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
  const base = { project, wall, environment: "sandbox", applied: [], sealing: [], next: [], done: false };
  const answers = script(project, wall);
  const bodies: Fields[] = [];
  const server = createServer((request, out) => {
    const chunks: Buffer[] = [];
    request.on("data", (chunk: Buffer) => chunks.push(chunk));
    request.on("end", () => {
      if (request.method === "GET") {
        out.writeHead(200, { "content-type": "application/json" });
        out.end(JSON.stringify(place));
        return;
      }
      const answer = answers[bodies.length];
      bodies.push(new Fields("a deploy call", parseJson(Buffer.concat(chunks).toString("utf8"))));
      out.writeHead(answer === undefined ? 500 : answer.status, { "content-type": "application/json" });
      out.end(JSON.stringify(answer === undefined ? {} : { ...base, ...answer.parts }));
    });
  });
  await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
  const address = server.address();
  if (address === null || typeof address !== "object") {
    throw new Error("the script listens on no port");
  }
  try {
    const outcome = await sreg({ url: `http://127.0.0.1:${address.port}`, secretKey }).deploy(DEFINITIONS, "sandbox", "moves the end of Memo", { ...options, ends_kinds: true });
    return { outcome, bodies, wall };
  } finally {
    await new Promise<void>((done) => server.close(() => done()));
  }
}

/** A step as the front writes it: every field there, the ones the act does not use empty. */
function step(act: string, project: Id, wall: Id, kind: string): object {
  return { act, wall, project, reason: `${act}s ${kind}`, attributes: [], kind, version: 0, class: 0, body: "", declaring: "" };
}

function ending(at: Date, life = "deprecated"): object {
  return { left_out: [], ending: [{ kind: "Memo", life, ends: Number(micros(at)) }] };
}

/** The bytes of the one act the call `index` of `ran` carries, the environment wall's. */
function command(ran: Ran, index: number): Buffer {
  const acts = ran.bodies[index]?.list("acts");
  const [act] = acts === undefined ? [] : acts;
  assert.ok(act !== undefined && acts?.length === 1);
  assert.equal(act.text("wall"), ran.wall);
  return Buffer.from(fromBase64(act.text("command")));
}

const holds = (bytes: Buffer, attribute: Id): boolean => bytes.includes(Buffer.from(idBytes(attribute)));

test("a deploy signs the deprecation the front asks and names the kind with its end", async () => {
  const ran = await deployed((project, wall) => [
    { status: 200, parts: { next: [step("deprecate", project, wall, "Memo")] } },
    { status: 200, parts: { applied: [{ wall, transaction: issueId() }], done: true, kind_ends: ending(END) } },
  ]);
  assert.equal(ran.outcome.case, "done");
  assert.deepEqual(ran.outcome.ending, [{ kind: "Memo", life: "deprecated", ends: micros(END) }]);
  assert.deepEqual(ran.outcome.ending.map(endDate), [END]);
  assert.deepEqual(ran.bodies.map((each) => each.boolean("ends_kinds")), [true, true]);
  const signed = command(ran, 1);
  assert.ok(holds(signed, ENDING.step) && holds(signed, ENDING.kind) && !holds(signed, ENDING.ends));
  assert.ok(signed.includes("deprecates Memo"));
});

test("a deploy signs the step that puts a kind back and names no end", async () => {
  const ran = await deployed((project, wall) => [
    { status: 200, parts: { next: [step("keep", project, wall, "Memo")], kind_ends: ending(END) } },
    { status: 200, parts: { done: true } },
  ]);
  assert.equal(ran.outcome.case, "done");
  assert.deepEqual(ran.outcome.ending, []);
  const signed = command(ran, 1);
  assert.ok(holds(signed, ENDING.step) && signed.includes("keeps Memo"));
});

test("an end asked, as a Date or as microseconds, is moved once the environment holds the file", async () => {
  for (const asked of [LATER, micros(LATER)]) {
    const ran = await deployed(
      (project, wall) => [
        { status: 200, parts: { next: [step("deprecate", project, wall, "Memo")] } },
        { status: 200, parts: { done: true, kind_ends: ending(END) } },
        { status: 200, parts: { done: true, kind_ends: ending(LATER) } },
      ],
      { ends: { Memo: asked } },
    );
    assert.equal(ran.outcome.case, "done");
    assert.equal(ran.outcome.calls, 3);
    assert.deepEqual(ran.outcome.ending.map(endDate), [LATER]);
    const signed = command(ran, 2);
    assert.ok(holds(signed, ENDING.ends) && signed.includes(Buffer.from(encodeValue(value.time(micros(LATER))))) && signed.includes("moves the end of Memo"));
  }
});

test("an end the environment holds already is signed for no second time", async () => {
  const ran = await deployed(() => [{ status: 200, parts: { done: true, kind_ends: ending(LATER, "retired") } }], { ends: { Memo: LATER } });
  assert.equal(ran.outcome.case, "done");
  assert.equal(ran.outcome.calls, 1);
  assert.deepEqual(ran.outcome.ending.map((each) => each.life), ["retired"]);
});

test("a refused step ends the deploy with the engine's code and words", async () => {
  for (const code of [Code.KindEndPassed, Code.KindRetired, Code.KindDeprecated, Code.KindNotDeprecated]) {
    const { outcome } = await deployed(
      (_project, wall) => [
        { status: 200, parts: { done: true, kind_ends: ending(END) } },
        { status: 409, parts: { kind_ends: ending(END), refused: { wall, code, says: "what it says", next: "what to do", transaction: issueId(), units: [], suggestions: [] } } },
      ],
      { ends: { Memo: 1n } },
    );
    assert.ok(outcome.case === "refused");
    assert.deepEqual([outcome.refusal.code, outcome.refusal.says, outcome.refusal.next], [code, "what it says", "what to do"]);
    assert.deepEqual(outcome.ending.map(endDate), [END]);
  }
});

test("a Date that holds no time is refused before any call", async () => {
  await assert.rejects(deployed(() => [], { ends: { Memo: new Date("no day") } }), KindEndNotATime);
});

test("each step states the engine's number and attributes and is the operation Declare", () => {
  const kind = { attribute: ENDING.kind, value: value.text("Memo") };
  const steps = [
    { step: { case: "deprecated" }, facts: [{ attribute: ENDING.step, value: value.number(1n) }, kind] },
    { step: { case: "ends_at", at: 7n }, facts: [{ attribute: ENDING.step, value: value.number(2n) }, kind, { attribute: ENDING.ends, value: value.time(7n) }] },
    { step: { case: "kept" }, facts: [{ attribute: ENDING.step, value: value.number(3n) }, kind] },
  ] as const;
  for (const each of steps) {
    const actionFacts = endFacts("Memo", each.step);
    assert.deepEqual(actionFacts, each.facts);
    assert.deepEqual(called({ ...emptyContent("ends"), actionFacts }), [Operation.Declare]);
  }
});

test("an end of a life the contract does not name is refused", () => {
  const answer = { project: issueId(), wall: issueId(), environment: "sandbox", applied: [], sealing: [], next: [], done: true, kind_ends: ending(END, "paused") };
  assert.throws(() => deployAnswerOf(new Fields("an answer", parseJson(JSON.stringify(answer)))), WireError);
});
