// The fields the server may state as null or leave out, read as it sends them, against a scripted fetch: a product recorded with no wall
// (crates/serve/src/platform/product.rs `recorded_product`), one founded with some of its walls (`founded_product`), a join that drew a key
// and one that drew none (member.rs `add_member`), and a refused read of money with its words and with none
// (crates/contract/src/refusal/showing.rs). An absence of the other form is a wire error naming the field.

import assert from "node:assert/strict";
import { test } from "node:test";
import { Fields, Front, idBytes, issueId, Json, KeyFile, keyNameOf, ledger, SECRET_PREFIX, Signer, SregRefusal, toBase64, WireError } from "../src/index.js";

interface Scripted {
  readonly status: number;
  readonly body: { [key: string]: Json };
}

/** What `asked` gives while each request in turn is answered by the next of `answers`. */
async function answered<T>(answers: readonly Scripted[], asked: () => Promise<T>): Promise<T> {
  const original = globalThis.fetch;
  const left = [...answers];
  globalThis.fetch = (async () => {
    const next = left.shift();
    if (next === undefined) {
      throw new Error("a request the script has no answer for");
    }
    return new Response(JSON.stringify(next.body), { status: next.status, headers: { "content-type": "application/json" } });
  }) as typeof fetch;
  try {
    return await asked();
  } finally {
    globalThis.fetch = original;
  }
}

function ok(body: { [key: string]: Json }): Scripted {
  return { status: 200, body };
}

async function portal(): Promise<Signer> {
  const file = await KeyFile.made();
  return new Signer(file.key, { organization: issueId(), origin: file.origin, keyId: file.id, agent: issueId(), action: issueId() });
}

/** The text of the secret of `file`'s key on the project wall `project`. */
function secretText(file: KeyFile, project: string): string {
  const bytes = Uint8Array.from([...file.key.exportSecret(), ...Buffer.from(project.split("-").join(""), "hex"), ...idBytes(file.origin), ...idBytes(file.id)]);
  return `${SECRET_PREFIX}${toBase64(bytes).split("+").join("-").split("/").join("_").split("=").join("")}`;
}

const named = (fields: Fields, name: string): string => fields.text(name);

function wireErrorOf(field: string): (failure: Error) => boolean {
  return (failure) => failure instanceof WireError && failure.message.includes(`no field ${field}`);
}

test("a field stated as null reads null, one left out is a wire error, and a value is read by its reader", () => {
  const fields = new Fields("an answer", { stated: "a wall", none: null, number: 7 });
  assert.equal(fields.nullable("stated", named), "a wall");
  assert.equal(fields.nullable("none", named), null);
  assert.throws(() => fields.nullable("absent", named), wireErrorOf("absent"));
  assert.throws(() => fields.nullable("number", named), (failure: Error) => failure instanceof WireError && failure.message.includes("number is not text"));
});

test("a field left out reads null, one stated as null is a wire error, and a value is read by its reader", () => {
  const fields = new Fields("an answer", { stated: "a key", none: null });
  assert.equal(fields.optional("stated", named), "a key");
  assert.equal(fields.optional("absent", named), null);
  assert.throws(() => fields.optional("none", named), (failure: Error) => failure instanceof WireError && failure.message.includes("none is not text"));
});

test("a product recorded with no wall is read with each wall and each creation null", async () => {
  const [product, developer, organization] = [issueId(), issueId(), issueId()];
  const signer = await portal();
  const body = { product, name: "Ledger", project_wall: null, live_wall: null, sandbox_wall: null, foundings: { project: null, live: null, sandbox: null } };
  const made = await answered([ok(body)], () => new Front("http://front.test").addProduct(signer, { developer, organization, name: "Ledger" }));
  assert.deepEqual(made, {
    product,
    name: "Ledger",
    projectOrganization: null,
    liveOrganization: null,
    sandboxOrganization: null,
    creations: { project: null, live: null, sandbox: null },
  });
});

test("a product founded with its project alone is read with that wall and its creation, the others null", async () => {
  const [product, developer, organization, project, founding] = [issueId(), issueId(), issueId(), issueId(), issueId()];
  const signer = await portal();
  const body = { product, name: "Ledger", project_wall: project, live_wall: null, sandbox_wall: null, foundings: { project: founding, live: null, sandbox: null } };
  const made = await answered([ok(body)], () => new Front("http://front.test").addProduct(signer, { developer, organization, name: "Ledger", project: { wall: project } }));
  assert.deepEqual([made.projectOrganization, made.liveOrganization, made.sandboxOrganization], [project, null, null]);
  assert.deepEqual(made.creations, { project: founding, live: null, sandbox: null });
});

test("a product's answer that leaves a wall out, which the server never does, is a wire error naming it", async () => {
  const [developer, organization] = [issueId(), issueId()];
  const signer = await portal();
  const body = { product: issueId(), name: "Ledger", project_wall: null, sandbox_wall: null, foundings: { project: null, live: null, sandbox: null } };
  await assert.rejects(
    answered([ok(body)], () => new Front("http://front.test").addProduct(signer, { developer, organization, name: "Ledger" })),
    wireErrorOf("live_wall"),
  );
});

test("a join that drew a key gives it with its secret, and one that drew none gives null", async () => {
  const [product, developer, wall, founding] = [issueId(), issueId(), issueId(), issueId()];
  const signer = await portal();
  const file = await KeyFile.made();
  const joined = { product, developer, sandbox_wall: wall, founding };
  const key = {
    key: file.id,
    name: "sandbox key",
    key_name: keyNameOf("sandbox", file.id),
    reason: "joins a product's sandbox wall",
    developer,
    tag: "person",
    role: "read-write",
    environment: "sandbox",
    secret: secretText(file, issueId()),
  };
  const join = (body: { [name: string]: Json }) => answered([ok(body)], () => new Front("http://front.test").addMember(signer, product, { developer, sandbox: { wall } }));
  const drawn = await join({ ...joined, key });
  assert.deepEqual([drawn.product, drawn.developer, drawn.sandboxOrganization, drawn.creation], [product, developer, wall, founding]);
  assert.ok(drawn.key !== null, "the key the join drew is given");
  assert.deepEqual([drawn.key.key, drawn.key.secret.id, drawn.key.environment, drawn.key.role], [file.id, file.id, "sandbox", "read-write"]);
  const none = await join(joined);
  assert.equal(none.key, null);
});

test("a refused read of money carries the front's words, and none when the front writes none", async () => {
  const file = await KeyFile.made();
  const [project, wall] = [issueId(), issueId()];
  const place = ok({
    key: file.id,
    name: "money",
    key_name: keyNameOf("sandbox", file.id),
    reason: "reads money",
    developer: issueId(),
    tag: "service",
    role: "read-write",
    environment: "sandbox",
    origin: file.origin,
    project: { wall: project, agent: issueId() },
    environment_wall: { wall, agent: issueId() },
  });
  const words = { says: "the wall holds no such unit", next: "read a unit the wall holds" };
  const refused = async (body: { [name: string]: Json }): Promise<SregRefusal> => {
    const failure = await answered([place, { status: 404, body }], () =>
      ledger({ url: "http://front.test", secretKey: secretText(file, project) })
        .holdings(issueId())
        .then(
          () => new Error("answered"),
          (raised: Error) => raised,
        ),
    );
    if (!(failure instanceof SregRefusal)) {
      throw failure;
    }
    return failure;
  };
  const said = await refused({ code: "JG1527", class: "unknown", ...words });
  assert.deepEqual([said.code, said.status, said.came, said.words], ["JG1527", 404, { case: "front" }, words]);
  const unsaid = await refused({ code: "JG1527", class: "unknown" });
  assert.deepEqual([unsaid.code, unsaid.words], ["JG1527", null]);
});
