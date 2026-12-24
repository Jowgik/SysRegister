// An app user's sign-in (row 128): the device nonce is base64url(SHA-256(public bytes)) and the sign-in posts the publishable id,
// ID token and public key to the wall's sign-in route with the page's Origin header, answering the signer of the device key.

import assert from "node:assert/strict";
import { createServer, IncomingMessage, ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";
import { test } from "node:test";
import { deviceNonce, Front, issueId, newDeviceKey, parseId, signIn, toBase64 } from "../src/index.js";

const ZERO_NONCE = "Zmh6rfhivXdsj8GLjp-OIAiXFIVu4jOzkCpZHQ1fKSU";

test("the device nonce is base64url(SHA-256(public bytes)) without padding", () => {
  assert.equal(deviceNonce(new Uint8Array(32)), ZERO_NONCE);
});

test("signIn posts the token key, token and device public key with the Origin header and answers the device signer", async () => {
  const seen: { path: string; origin: string; body: string }[] = [];
  const ids = [issueId(), issueId(), issueId(), issueId()];
  const server = createServer((request: IncomingMessage, reply: ServerResponse) => {
    const parts: Buffer[] = [];
    request.on("data", (part: Buffer) => parts.push(part));
    request.on("end", () => {
      const origin = request.headers.origin;
      const path = request.url === undefined ? "" : request.url;
      seen.push({ path, origin: typeof origin === "string" ? origin : "", body: Buffer.concat(parts).toString("utf8") });
      reply.writeHead(200, { "content-type": "application/json" });
      reply.end(JSON.stringify({ wall: ids[0], agent: ids[1], origin: ids[2], key: ids[3] }));
    });
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", () => resolve()));
  try {
    const port = (server.address() as AddressInfo).port;
    const front = new Front(`http://127.0.0.1:${port}`);
    const device = await newDeviceKey();
    const wall = issueId();
    const signed = await signIn(front, wall, "pub-1", "id-token-1", "https://app.example", device);
    assert.equal(seen.length, 1);
    const first = seen[0];
    if (first === undefined) throw new Error("no sign-in request was seen");
    assert.equal(first.path, `/v1/walls/${wall}/sign-in`);
    assert.equal(first.origin, "https://app.example");
    assert.deepEqual(JSON.parse(first.body), { publishable: "pub-1", token: "id-token-1", public: toBase64(device.publicBytes) });
    const wallId = ids[0];
    if (wallId === undefined) throw new Error("no wall id");
    assert.equal(signed.wall, parseId(wallId));
    assert.equal(signed.signer.place.organization, signed.wall);
    assert.equal(signed.signer.place.agent, signed.agent);
    assert.equal(signed.signer.place.keyId, signed.key);
    assert.equal(signed.signer.place.origin, signed.origin);
  } finally {
    await new Promise<void>((resolve) => server.close(() => resolve()));
  }
});
