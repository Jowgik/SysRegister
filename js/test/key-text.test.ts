// The text of a key made on the keys route: given once, to be saved, and shown by nothing after.

import assert from "node:assert/strict";
import { test } from "node:test";
import { inspect } from "node:util";
import { Front, idBytes, issueId, KeyFile, keyNameOf, KeyTextTaken, SECRET_PREFIX, Signer } from "../src/index.js";

test("a key made gives its text once, and no later call, JSON or inspection shows it", async () => {
  const file = await KeyFile.made();
  const [product, developer] = [issueId(), issueId()];
  const portal = new Signer(file.key, { organization: issueId(), origin: file.origin, keyId: file.id, agent: issueId(), action: issueId() });
  const hidden = Buffer.concat([file.key.exportSecret(), idBytes(issueId()), idBytes(file.origin), idBytes(file.id)]).toString("base64url");
  const order = { developer, environment: "sandbox", name: "sandbox service", reason: "a test key", tag: "service", role: "read-write" } as const;
  const answer = { ...order, key: file.id, key_name: keyNameOf("sandbox", file.id), secret: SECRET_PREFIX + hidden };
  const original = globalThis.fetch;
  globalThis.fetch = (async () => new Response(JSON.stringify(answer), { status: 200, headers: { "content-type": "application/json" } })) as typeof fetch;
  try {
    const issued = await new Front("http://front.test").newKey(portal, product, order);
    const shown = (): string => JSON.stringify(issued) + inspect(issued, { showHidden: true });
    assert.ok(!shown().includes(hidden), "nothing shows the text before it is taken");
    assert.ok(issued.text.take() === answer.secret, "the text taken is the one the front answered");
    assert.throws(
      () => issued.text.take(),
      (failure) => failure instanceof KeyTextTaken && !failure.message.includes(hidden),
    );
    assert.ok(!shown().includes(hidden), "nothing shows the text after it is taken");
    assert.equal(issued.secret.id, file.id);
  } finally {
    globalThis.fetch = original;
  }
});
