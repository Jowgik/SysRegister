"""A wall's token keys on both clients: each call's request byte for byte, its proof, and the answer read by the contract's own types.

The expected target and body are written out here, and the digest the proof must sign is hashed here from the fields the engine names
(crates/contract/src/wire/asked: the read tag, 35 for the token keys, the wall, the method, the target and the body), not by the SDK's
`operation_hash`.
"""

from __future__ import annotations

import asyncio
import hashlib
import inspect
import json
from collections.abc import Callable, Coroutine

import httpx
import pytest
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

import sysregister
from sysregister import aio
from sysregister.answers import TokenIssuer, TokenKey, TokenKeys, TokenKeySettings, token_key_settings_of
from sysregister.claim import Claim, NoCustomKey, message
from sysregister.errors import SregRefusal
from sysregister.fields import Fields, parse_json
from sysregister.ids import Id, id_bytes, parse_id
from sysregister.octets import from_base64, to_base64
from sysregister.token_keys import TokenKeyCalls, TokenKeyClient, settings_text
from tests.test_aio_routes import counted
from tests.test_developer import ENV_AGENT, ENV_WALL, KEY, ORIGIN, PUBLIC, SECRET_TEXT, place_answer

PRODUCT, ROLE, MORE, ISSUER_FACT, SUBJECT_FACT, TOKEN_FACT, TOKEN_KEY_ID = (parse_id(f"01950000-0000-7000-8000-0000000001{number:02x}") for number in range(7))
PUBLIC_BYTES = bytes(range(32))

SETTINGS = TokenKeySettings(
    issuer_fact=ISSUER_FACT,
    issuers=(TokenIssuer(audience="app-client", discovery="https://issuer.example/.well-known/openid-configuration", issuer="https://issuer.example"),),
    kind="User",
    more_roles=(MORE,),
    origins=("https://app.example",),
    role=ROLE,
    subject_fact=SUBJECT_FACT,
    token_fact=TOKEN_FACT,
)
UNKEPT = TokenKeySettings(ISSUER_FACT, (), "User", (), (), ROLE, SUBJECT_FACT, None)

SETTINGS_BODY = (
    f'{{"issuerFact":"{ISSUER_FACT}","issuers":[{{"audience":"app-client","discovery":"https://issuer.example/.well-known/openid-configuration",'
    f'"issuer":"https://issuer.example"}}],"kind":"User","moreRoles":["{MORE}"],"origins":["https://app.example"],"role":"{ROLE}",'
    f'"subjectFact":"{SUBJECT_FACT}","tokenFact":"{TOKEN_FACT}"}}'
)
UNKEPT_BODY = f'{{"issuerFact":"{ISSUER_FACT}","issuers":[],"kind":"User","moreRoles":[],"origins":[],"role":"{ROLE}","subjectFact":"{SUBJECT_FACT}"}}'
BASE = f"/v1/products/{PRODUCT}/walls/{ENV_WALL}/token-keys"

KEY_ANSWER: dict[str, object] = {
    "agent": ENV_AGENT,
    "key": KEY,
    "origin": ORIGIN,
    "public": to_base64(PUBLIC_BYTES),
    "publishable": TOKEN_KEY_ID,
    "settings": json.loads(SETTINGS_BODY),
    "standing": True,
}
MADE = TokenKey(ENV_AGENT, KEY, ORIGIN, PUBLIC_BYTES, TOKEN_KEY_ID, SETTINGS, True)
LISTED = TokenKeys(ENV_WALL, (MADE,))

CASES: tuple[tuple[str, tuple[object, ...], str, str, str, dict[str, object], object], ...] = (
    ("add", (SETTINGS,), "POST", BASE, SETTINGS_BODY, KEY_ANSWER, MADE),
    ("list", (), "GET", BASE, "", {"wall": ENV_WALL, "keys": [KEY_ANSWER]}, LISTED),
    ("change_settings", (TOKEN_KEY_ID, SETTINGS), "POST", f"{BASE}/{TOKEN_KEY_ID}/settings", SETTINGS_BODY, KEY_ANSWER, MADE),
    ("change_settings", (TOKEN_KEY_ID, UNKEPT), "POST", f"{BASE}/{TOKEN_KEY_ID}/settings", UNKEPT_BODY, KEY_ANSWER, MADE),
)


class FakeFront:
    """It answers the key's place, and every other request with `status` and `answer`, keeping it."""

    def __init__(self, status: int, answer: dict[str, object]) -> None:
        self.status = status
        self.answer = answer
        self.sent: list[httpx.Request] = []

    def __call__(self, request: httpx.Request) -> httpx.Response:
        if request.url.path.endswith("/place"):
            return httpx.Response(200, json={**place_answer(), "product": PRODUCT})
        self.sent.append(request)
        return httpx.Response(self.status, json=self.answer)


def by_blocking(front: FakeFront, name: str, given: tuple[object, ...]) -> object:
    db = sysregister.sreg("http://front.test", SECRET_TEXT, client=httpx.Client(transport=httpx.MockTransport(front)))
    call: Callable[..., object] = getattr(db.token_keys(), name)
    return call(*given)


def by_awaiting(front: FakeFront, name: str, given: tuple[object, ...]) -> object:
    async def run() -> object:
        async with httpx.AsyncClient(transport=httpx.MockTransport(front)) as client:
            call: Callable[..., Coroutine[object, object, object]] = getattr(aio.sreg("http://front.test", SECRET_TEXT, client=client).token_keys(), name)
            return await call(*given)

    return asyncio.run(run())


def sized(tag: int, content: bytes) -> bytes:
    return bytes([tag]) + len(content).to_bytes(4, "big") + content


def digest_of(wall: Id, method: str, target: str, body: str) -> bytes:
    """sha256 of the Command leaf `Asked::request` writes for the token keys, number 35."""
    asked = bytes([4]) + (35).to_bytes(8, "big")
    held = sized(6, b"jowgik.front.read.1") + asked + bytes([1]) + id_bytes(wall)
    return hashlib.sha256(bytes([0x14]) + held + sized(6, method.encode()) + sized(6, target.encode()) + sized(7, body.encode())).digest()


def proven(request: httpx.Request, digest: bytes) -> None:
    proof = json.loads(request.headers["jowgik-proof"])
    claim = Claim(ENV_WALL, parse_id(proof["id"]), parse_id(proof["origin"]), parse_id(proof["agent"]), parse_id(proof["action"]), digest, NoCustomKey())
    assert (claim.origin, claim.agent, proof["key"]) == (ORIGIN, ENV_AGENT, KEY)
    Ed25519PublicKey.from_public_bytes(PUBLIC).verify(from_base64(proof["signature"]), message(claim, KEY))


@pytest.mark.parametrize(("name", "given", "method", "target", "body", "answer", "read"), CASES, ids=["add", "list", "change", "change-no-token-fact"])
def test_each_call_sends_the_same_proven_bytes_on_both_clients_and_reads_the_answer(
    monkeypatch: pytest.MonkeyPatch, name: str, given: tuple[object, ...], method: str, target: str, body: str, answer: dict[str, object], read: object
) -> None:
    sent: list[httpx.Request] = []
    for run in (by_blocking, by_awaiting):
        front = FakeFront(200, answer)
        counted(monkeypatch)
        assert run(front, name, given) == read
        (request,) = front.sent
        assert (request.method, request.url.raw_path.decode("ascii"), request.content.decode("utf-8")) == (method, target, body)
        assert request.headers["x-sreg-product"] == PRODUCT
        proven(request, digest_of(ENV_WALL, method, target, body))
        sent.append(request)
    assert sorted(sent[0].headers.items()) == sorted(sent[1].headers.items())


@pytest.mark.parametrize("run", [by_blocking, by_awaiting])
def test_the_fronts_refusal_is_raised_with_its_code(run: Callable[[FakeFront, str, tuple[object, ...]], object]) -> None:
    with pytest.raises(SregRefusal) as refused:
        run(FakeFront(409, {"code": "JG0900", "says": "the front refuses", "next": "ask again"}), "list", ())
    assert (refused.value.code, refused.value.status) == ("JG0900", 409)


@pytest.mark.parametrize("settings", [SETTINGS, UNKEPT])
def test_the_settings_sent_are_read_back_as_the_same_settings(settings: TokenKeySettings) -> None:
    assert token_key_settings_of(Fields("settings", parse_json(settings_text(settings)))) == settings


def test_every_call_is_on_both_clients_with_the_same_parameters_and_words() -> None:
    names = {name for name, held in vars(TokenKeyClient).items() if callable(held) and not name.startswith("_")}
    assert names == {name for name, *_ in CASES}
    for name in names:
        one, other = getattr(TokenKeyClient, name), getattr(TokenKeyCalls, name)
        assert list(inspect.signature(one).parameters.values()) == list(inspect.signature(other).parameters.values())
        assert one.__doc__ == other.__doc__
