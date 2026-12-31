// A grant given within a scope (ADR 0009; ADR 0005 section 4). The bytes the SDK writes for a grant open, within each clause the engine holds,
// within all four and for a read are held equal, byte for byte, to what the engine wrote for the same grant (crates/front/tests/bytes_scope.rs
// writes the file this reads), so a scope a developer states is the scope the engine reads. Nothing here is a typed expectation of bytes.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import {
  called,
  Clause,
  CommandHost,
  Content,
  Fields,
  fromBase64,
  grantContent,
  Grants,
  hash,
  issueId,
  openScope,
  Operation,
  OriginKey,
  parseId,
  parseJson,
  Scope,
  scopeBytes,
  signCommandUnder,
  Signer,
  toHex,
  value,
  WireError,
  within,
} from "../src/index.js";
import { need } from "./env.js";

/** The clause the engine's input `of` names, stated as a developer states it: the ids in the order given, one of them twice. */
function clauseOf(of: Fields): Clause {
  const named = of.text("clause");
  switch (named) {
    case "kind":
      return { clause: "kind", kind: of.text("kind") };
    case "fields":
      return { clause: "fields", fields: of.list("fields").map((each) => parseId(each.text("value"))) };
    case "holds":
      return {
        clause: "holds",
        rule: { left: { fact: { holder: "unit", attribute: parseId(of.text("attribute")), type: "text" } }, operator: "equal", right: { constant: { fact: value.text(of.text("text")) } } },
      };
    case "moves":
      return { clause: "moves", measure: parseId(of.text("measure")), atMost: of.whole("at_most") };
    default:
      throw new WireError("a clause", `the engine wrote a clause this test does not know: ${named}`);
  }
}

function scopeOf(clauses: readonly Clause[]): Scope {
  const [first, ...rest] = clauses;
  return first === undefined ? openScope : within(first, ...rest);
}

function operationOf(number: number): Operation {
  const found = [Operation.State, Operation.Read].find((each) => each === number);
  if (found === undefined) {
    throw new WireError("an operation", `the engine wrote a grant of the operation ${number}, which this test does not know`);
  }
  return found;
}

test("a grant within a scope is the bytes the engine writes for the same grant, for every clause it holds", () => {
  const engine = new Fields("grant_scopes.json", parseJson(readFileSync(join(need("JOWGIK_BYTES_DIR"), "grant_scopes.json"), "utf8")));
  const wall = parseId(engine.text("wall"));
  const place = { organization: wall, origin: parseId(engine.text("origin")), keyId: parseId(engine.text("key")), agent: parseId(engine.text("agent")), action: parseId(engine.text("action")) };
  const signer = new Signer(OriginKey.fromSecret(fromBase64(engine.text("secret"))), place);
  const seen = new Set<string>();
  const grants = engine.list("grants");
  assert.equal(grants.length, 7, "the engine wrote an open grant, one within all four clauses, one within each and one read");
  for (const each of grants) {
    const clauses = each.list("clauses").map(clauseOf);
    clauses.forEach((clause) => seen.add(clause.clause));
    const what = `a grant within [${clauses.map((clause) => clause.clause).join(", ")}]`;
    const scope = scopeOf(clauses);
    assert.equal(toHex(scopeBytes(scope)), toHex(fromBase64(each.text("scope"))), `${what}: its scope`);
    const { content } = grantContent(wall, parseId(each.text("transaction")), engine.text("reason"), operationOf(each.number("operation")), [parseId(engine.text("holder"))], scope);
    assert.equal(toHex(hash(content)), toHex(fromBase64(each.text("hash"))), `${what}: the hash its claim signs`);
    const made = signCommandUnder(signer, content, parseId(engine.text("claim")));
    assert.equal(toHex(made.bytes), toHex(fromBase64(each.text("command"))), `${what}: its command`);
  }
  assert.deepEqual([...seen].sort(), ["fields", "holds", "kind", "moves"], "every clause was held equal");
});

test("grants().create sends the scope it is given, a read grant among them, and an open one when none is named", async () => {
  const sent: Content[] = [];
  const signer = new Signer(OriginKey.fromSecret(Uint8Array.from({ length: 32 }, (_each, at) => at)), { organization: issueId(), origin: issueId(), keyId: issueId(), agent: issueId(), action: issueId() });
  const host: CommandHost = {
    signer: async () => signer,
    act: async (_signer, content) => {
      sent.push(content);
      return { transaction: content.transaction, time: 1n, units: [], started: [], first: true };
    },
  };
  const grants = new Grants(host);
  const scope = within({ clause: "fields", fields: [issueId()] });
  await grants.create(Operation.Read, [issueId()], {}, scope);
  await grants.create(Operation.State, [issueId()]);
  assert.deepEqual(sent.map((content) => called(content)), [[Operation.Grant], [Operation.Grant]]);
  assert.deepEqual(
    sent.map((content) => content.grants.map((each) => toHex(each.scopeBytes))),
    [[toHex(scopeBytes(scope))], [toHex(scopeBytes(openScope))]],
  );
  assert.notEqual(toHex(scopeBytes(scope)), toHex(scopeBytes(openScope)), "a limited scope is never written as an open one");
});
