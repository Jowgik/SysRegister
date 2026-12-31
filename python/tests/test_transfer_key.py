"""The idempotency key of a transfer (src/sysregister/money.py): `Ledger.transfer` signs the key it is given as the custom key of the claim
inside the signed command, and signs the claim's own id when none is given. The front here is httpx's mock transport."""

from __future__ import annotations

import base64
import json

import httpx
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

from sysregister.claim import Claim, CustomKey, message
from sysregister.ids import Id, id_bytes, issue_id, parse_id
from sysregister.money import Ledger, Move, ledger
from sysregister.octets import from_base64
from sysregister.secretkey import SECRET_PREFIX, SecretKey

WALL, ORIGIN, KEY = issue_id(), issue_id(), issue_id()
SECRET_TEXT = SECRET_PREFIX + base64.urlsafe_b64encode(bytes(range(1, 33)) + id_bytes(WALL) + id_bytes(ORIGIN) + id_bytes(KEY)).decode("ascii").rstrip("=")
PUBLIC = SecretKey.parse(SECRET_TEXT).key.public_bytes

# Where a stored command holds its claim (`encode` and `put_received`): after the 8 bytes of the trigger's case, five ids, the payload,
# the custom key's case.
CLAIM_AT = 8
ID_BYTES = 16
PAYLOAD_AT = CLAIM_AT + 5 * ID_BYTES
CUSTOM_AT = PAYLOAD_AT + 32
CUSTOM_KEY_CASE = 2


def id_at(command: bytes, at: int) -> Id:
    text = command[at : at + ID_BYTES].hex()
    return parse_id("-".join((text[:8], text[8:12], text[12:16], text[16:20], text[20:])))


def signed_key(command: bytes) -> tuple[Id, str]:
    """The claim id and the custom key of a sent command, once its signature is proven over a claim that holds that key."""
    assert int.from_bytes(command[CUSTOM_AT : CUSTOM_AT + 8], "big") == CUSTOM_KEY_CASE, "the claim holds a custom key"
    text_at = CUSTOM_AT + 16
    key_at = text_at + int.from_bytes(command[CUSTOM_AT + 8 : text_at], "big")
    custom = command[text_at:key_at].decode("utf-8")
    organization, claim_id, origin, agent, action = (id_at(command, CLAIM_AT + each * ID_BYTES) for each in range(5))
    claim = Claim(organization, claim_id, origin, agent, action, command[PAYLOAD_AT:CUSTOM_AT], CustomKey(custom))
    signature_at = key_at + ID_BYTES
    Ed25519PublicKey.from_public_bytes(PUBLIC).verify(command[signature_at : signature_at + 64], message(claim, id_at(command, key_at)))
    return claim_id, custom


def bank(commands: list[bytes]) -> Ledger:
    """A ledger whose front answers where the key signs and keeps each command it is sent."""
    place = {
        "key": KEY,
        "name": "jk_key_test_abcdefghijklmnopqrstuvwx",
        "environment": "sandbox",
        "origin": ORIGIN,
        "project": {"wall": WALL, "agent": issue_id()},
        "environment_wall": {"wall": issue_id(), "agent": issue_id()},
        "key_name": "jk_key_test_abcdefghijklmnopqrstuvwx",
        "reason": None,
        "tag": None,
        "role": None,
    }

    def handler(request: httpx.Request) -> httpx.Response:
        if request.method != "POST":
            return httpx.Response(200, json=place)
        commands.append(from_base64(str(json.loads(request.content)["command"])))
        return httpx.Response(200, json={"outcome": "applied", "transaction": issue_id(), "time": 1, "units": [], "started": []})

    return ledger("http://front.test", SECRET_TEXT, client=httpx.Client(transport=httpx.MockTransport(handler)))


def test_a_transfer_sent_with_an_idempotency_key_carries_that_key_in_the_signed_claim() -> None:
    commands: list[bytes] = []
    bank(commands).transfer([Move("KRW", 1000, issue_id(), issue_id())], reason="pays", idempotency_key="pay-order-42")
    assert [signed_key(each)[1] for each in commands] == ["pay-order-42"]


def test_a_transfer_sent_with_no_idempotency_key_carries_its_claims_id_as_the_key() -> None:
    commands: list[bytes] = []
    bank(commands).transfer([Move("KRW", 1000, issue_id(), issue_id())])
    assert len(commands) == 1
    claim_id, custom = signed_key(commands[0])
    assert custom == claim_id
