"""An app user's sign-in (row 128): the device nonce is base64url(SHA-256(public bytes)) and the sign-in posts the publishable id,
ID token and public key to the wall's sign-in route with the page's Origin header, answering the signer of the device key."""

from __future__ import annotations

import base64
import hashlib
import json

import httpx

from sysregister.client import Front
from sysregister.ids import issue_id
from sysregister.key import OriginKey
from sysregister.octets import to_base64
from sysregister.sign_in import device_nonce, sign_in

ZERO_NONCE = "Zmh6rfhivXdsj8GLjp-OIAiXFIVu4jOzkCpZHQ1fKSU"


def test_the_device_nonce_is_base64url_sha256_of_the_public_bytes_without_padding() -> None:
    assert device_nonce(bytes(32)) == ZERO_NONCE
    assert base64.urlsafe_b64encode(hashlib.sha256(bytes(32)).digest()).decode("ascii").rstrip("=") == ZERO_NONCE


def test_sign_in_posts_the_token_key_token_and_device_public_key_with_origin_and_answers_the_device_signer() -> None:
    seen: list[tuple[str, str, str]] = []
    ids = [issue_id(), issue_id(), issue_id(), issue_id()]

    def handler(request: httpx.Request) -> httpx.Response:
        seen.append((request.url.path, request.headers.get("origin", ""), request.content.decode("utf-8")))
        answer = {"wall": ids[0], "agent": ids[1], "origin": ids[2], "key": ids[3]}
        return httpx.Response(200, json=answer)

    client = httpx.Client(transport=httpx.MockTransport(handler))
    front = Front("http://front.example", client=client)
    device = OriginKey.generate()
    wall = issue_id()
    signed = sign_in(front, wall, "pub-1", "id-token-1", "https://app.example", device)
    assert seen == [("/v1/walls/" + wall + "/sign-in", "https://app.example", json.dumps({"publishable": "pub-1", "token": "id-token-1", "public": to_base64(device.public_bytes)}))]
    assert signed.wall == ids[0]
    assert signed.signer.place.organization == signed.wall
    assert signed.signer.place.agent == signed.agent
    assert signed.signer.place.key_id == signed.key
    assert signed.signer.place.origin == signed.origin
    client.close()
