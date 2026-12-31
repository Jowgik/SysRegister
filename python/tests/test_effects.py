"""The typed effect routes (contract 32): reserve, confirm, release and reconcile under one stable operation key, their
EffectAnswerBody decoder and the proof each call signs (`Asked::request` numbers 37 to 40, crates/contract/src/wire/asked/mod.rs)."""

from __future__ import annotations

import json
from collections.abc import Callable
from typing import TypeVar

import httpx
import pytest
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

from sysregister.answers import EffectAnswerBody, effect_answer_body_of
from sysregister.claim import Claim, NoCustomKey, Signer, message
from sysregister.client import Front
from sysregister.errors import WireError
from sysregister.fields import Fields
from sysregister.ids import parse_id
from sysregister.key import OriginKey, Place
from sysregister.octets import from_base64

WALL = parse_id("01950000-0000-7000-8000-000000000001")
PERMIT = parse_id("01950000-0000-7000-8000-000000000002")
PLACE = Place(
    organization=WALL,
    origin=parse_id("01950000-0000-7000-8000-000000000003"),
    key_id=parse_id("01950000-0000-7000-8000-000000000004"),
    agent=parse_id("01950000-0000-7000-8000-000000000005"),
)
KEY = OriginKey(bytes([7] * 32))
SIGNER = Signer(KEY, PLACE)
BASE = f"/v1/walls/{WALL}/effects"
T = TypeVar("T")


def scripted(status: int, answer: dict[str, object], call: Callable[[Front], T]) -> tuple[httpx.Request, T]:
    seen: list[httpx.Request] = []

    def front(request: httpx.Request) -> httpx.Response:
        seen.append(request)
        return httpx.Response(status, json=answer)

    result = call(Front("http://front.invalid", client=httpx.Client(transport=httpx.MockTransport(front))))
    assert len(seen) == 1
    return seen[0], result


def proves(proof: dict[str, str], digest: str) -> None:
    claim = Claim(WALL, parse_id(proof["id"]), parse_id(proof["origin"]), parse_id(proof["agent"]), parse_id(proof["action"]), bytes.fromhex(digest), NoCustomKey())
    assert claim.origin == PLACE.origin and claim.agent == PLACE.agent and parse_id(proof["key"]) == PLACE.key_id and "custom" not in proof
    Ed25519PublicKey.from_public_bytes(KEY.public_bytes).verify(from_base64(proof["signature"]), message(claim, PLACE.key_id))


def test_each_effect_route_sends_its_key_with_a_proof_over_asked_request_37_to_40_and_reads_effect_answer_body() -> None:
    cases: tuple[tuple[str, str, str, dict[str, object]], ...] = (
        ("reserve_effect", "reserve", "bfb1965eeb1918fa5da6a11daac116b1f9334249ff65d90fee5d8732c87d04d8", {"key": "op-1", "state": "reserved", "permitConsumed": False, "outboxState": None, "at": 9}),
        ("confirm_effect", "confirm", "0c9f45906ba4031e91900633f6f17ae9711b26ff3dd75926560168ad4fd7c32b", {"key": "op-1", "state": "applied", "permit": PERMIT, "permitConsumed": True, "outboxState": "pending", "outboxOwner": PLACE.agent, "outboxClaimedUntil": 10, "at": 9}),
        ("release_effect", "release", "facb8a0ea6d7fd073b80925d0e3750df57a77bc1182320faf17e71db1b1413a0", {"key": "op-1", "state": "declined", "permitConsumed": False, "outboxState": "declined", "at": 9}),
        ("reconcile_effect", "reconcile", "c8e71a2cfb67785518f2a90df343f2192572b73788ed01d0465d572129333599", {"key": "op-1", "state": "reconciled", "permitConsumed": False, "outboxState": "reconciled", "at": 9}),
    )
    for method, action, digest, answer in cases:
        if method == "reserve_effect":
            request, result = scripted(200, answer, lambda front: front.reserve_effect(SIGNER, "op-1"))
        elif method == "confirm_effect":
            request, result = scripted(200, answer, lambda front: front.confirm_effect(SIGNER, "op-1"))
        elif method == "release_effect":
            request, result = scripted(200, answer, lambda front: front.release_effect(SIGNER, "op-1"))
        else:
            request, result = scripted(200, answer, lambda front: front.reconcile_effect(SIGNER, "op-1"))
        assert request.method == "POST"
        assert request.url.raw_path.decode("ascii") == f"{BASE}/{action}"
        assert request.content.decode("utf-8") == '{"key":"op-1"}'
        proves(json.loads(request.headers["jowgik-proof"]), digest)
        assert isinstance(result, EffectAnswerBody)
        assert (result.key, result.state, result.outbox_state, result.at) == ("op-1", answer["state"], answer["outboxState"], 9)


def test_an_effect_answer_with_a_state_or_an_outbox_state_outside_the_closed_words_is_a_wire_error_and_a_null_state_reads_none() -> None:
    answer: dict[str, object] = {"key": "op-1", "state": None, "permitConsumed": False, "outboxState": None, "at": 9}
    _, result = scripted(200, answer, lambda front: front.reserve_effect(SIGNER, "op-1"))
    assert (result.state, result.outbox_state, result.permit, result.outbox_owner, result.outbox_claimed_until) == (None, None, None, None, None)
    for bad in ({**answer, "state": "pending"}, {**answer, "outboxState": "applied"}, {**answer, "at": 9.5}):
        with pytest.raises(WireError):
            scripted(200, bad, lambda front: front.reserve_effect(SIGNER, "op-1"))


def test_the_effect_answer_decoder_reads_every_field_of_the_full_answer() -> None:
    answer = {"key": "op-1", "state": "applied", "permit": PERMIT, "permitConsumed": True, "outboxState": "claimed", "outboxOwner": PLACE.agent, "outboxClaimedUntil": 10, "at": 9}
    decoded = effect_answer_body_of(Fields("an effect answer", answer))
    assert decoded == EffectAnswerBody("op-1", "applied", PERMIT, True, "claimed", PLACE.agent, 10, 9)
