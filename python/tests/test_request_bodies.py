"""The exact text of every request body the client sends, held as written here byte for byte: the front reads a body by its fields and a
proof signs its bytes, so a change of a body's type must change none of them. No front is needed: each request is answered with a refusal.
"""

from __future__ import annotations

import json
from collections.abc import Callable

import httpx
import pytest

from sysregister.body import body_hash
from sysregister.claim import Signer
from sysregister.client import Front, PlatformIds
from sysregister.command import Operation, SignedCommand
from sysregister.errors import SregRefusal
from sysregister.ids import parse_id
from sysregister.key import OriginKey, Place
from sysregister.octets import to_base64
from sysregister.platform import Platform
from sysregister.sign_in import sign_in

from .test_developer import DEFINITIONS, ENV_WALL, DeployFront, connect, deploy_answer

WALL = parse_id("01950000-0000-7000-8000-000000000001")
PRODUCT = parse_id("01950000-0000-7000-8000-000000000002")
ORIGIN = parse_id("01950000-0000-7000-8000-000000000003")
KEY_ID = parse_id("01950000-0000-7000-8000-000000000004")
AGENT = parse_id("01950000-0000-7000-8000-000000000005")
ACTION = parse_id("01950000-0000-7000-8000-000000000006")
UNIT = parse_id("01950000-0000-7000-8000-000000000007")
DEVELOPER = parse_id("01950000-0000-7000-8000-000000000008")
KEY = OriginKey(bytes([7] * 32))
SIGNER = Signer(KEY, Place(WALL, ORIGIN, KEY_ID, AGENT))
COMMAND = SignedCommand(bytes([1, 2, 3]), UNIT, Operation.START, (Operation.START,))


def sent(call: Callable[[Front], object]) -> str:
    """The body of the one request `call` sends, which the scripted front refuses."""
    seen: list[str] = []

    def refusing(request: httpx.Request) -> httpx.Response:
        seen.append(request.content.decode("utf-8"))
        return httpx.Response(409, json={"code": "JG1539"})

    with pytest.raises(SregRefusal):
        call(Front("http://front.invalid", client=httpx.Client(transport=httpx.MockTransport(refusing))))
    assert len(seen) == 1
    return seen[0]


def platform(front: Front) -> Platform:
    return Platform(front, SIGNER, PlatformIds(WALL, ORIGIN, AGENT, ACTION, KEY_ID))


def proof_text(proof: dict[str, str], custom: str) -> str:
    """The text of `proof`: the signer's own ids in their places, and the claim's id, action and signature, which each request makes new."""
    return (
        f'{{"id": "{proof["id"]}", "origin": "{ORIGIN}", "agent": "{AGENT}", "action": "{proof["action"]}", '
        f'"key": "{KEY_ID}", "signature": "{proof["signature"]}"{custom}}}'
    )


def test_each_body_with_no_proof_in_it_is_the_exact_text_written_here() -> None:
    cases: tuple[tuple[str, Callable[[Front], object]], ...] = (
        ('{"environment": "sandbox"}', lambda front: platform(front).issue_wall("sandbox")),
        ('{"command": "AQID"}', lambda front: front.act(WALL, COMMAND)),
        ('{"account": "dev@example.test", "organization": "Acme"}', lambda front: platform(front).start_developer("dev@example.test", "Acme")),
        (
            f'{{"developer": "{DEVELOPER}", "organization": "{WALL}", "name": "Shop", "project": {{"wall": "{UNIT}"}}}}',
            lambda front: platform(front).add_product(DEVELOPER, WALL, "Shop", UNIT),
        ),
        (
            f'{{"developer": "{DEVELOPER}", "organization": "{WALL}", "name": "Shop", "project": {{"wall": "{UNIT}"}}, '
            f'"live": {{"wall": "{AGENT}"}}, "sandbox": {{"wall": "{ORIGIN}"}}}}',
            lambda front: platform(front).add_product(DEVELOPER, WALL, "Shop", UNIT, live=AGENT, sandbox=ORIGIN),
        ),
        (
            f'{{"developer": "{DEVELOPER}", "environment": "production", "name": "n", "reason": "r", "tag": "service", "role": "read"}}',
            lambda front: platform(front).new_key(PRODUCT, DEVELOPER, "production", "n", "r", "service", "read"),
        ),
        (f'{{"developer": "{DEVELOPER}", "live": {{"wall": "{UNIT}"}}}}', lambda front: platform(front).add_live(PRODUCT, DEVELOPER, UNIT)),
        (f'{{"developer": "{DEVELOPER}", "sandbox": {{"wall": "{UNIT}"}}}}', lambda front: platform(front).add_member(PRODUCT, DEVELOPER, UNIT)),
        (f'{{"developer": "{DEVELOPER}"}}', lambda front: platform(front).delete_product(PRODUCT, DEVELOPER)),
        ('{"url":"https://hooks.example.test/a"}', lambda front: front.add_webhook(SIGNER, "https://hooks.example.test/a")),
        ('{"version":3}', lambda front: front.add_readiness_run(SIGNER, 3)),
        ('{"version":3,"suiteExit":0}', lambda front: front.add_readiness_run(SIGNER, 3, 0)),
        ("{}", lambda front: front.export_wall(SIGNER)),
        (f'{{"kind":"act","id":"{UNIT}"}}', lambda front: front.verify(SIGNER, "act", UNIT)),
        ('{"key":"op-1"}', lambda front: front.reserve_effect(SIGNER, "op-1")),
        ('{"key":"op-1"}', lambda front: front.confirm_effect(SIGNER, "op-1")),
        ('{"key":"op-1"}', lambda front: front.release_effect(SIGNER, "op-1")),
        ('{"key":"op-1"}', lambda front: front.reconcile_effect(SIGNER, "op-1")),
        (
            f'{{"publishable": "pub-1", "token": "t", "public": "{to_base64(KEY.public_bytes)}"}}',
            lambda front: sign_in(front, WALL, "pub-1", "t", None, KEY),
        ),
    )
    for text, call in cases:
        assert sent(call) == text


def test_each_body_that_carries_a_proof_is_the_exact_text_written_here_the_proofs_fields_in_its_one_order() -> None:
    read = sent(lambda front: front.read_facts(SIGNER, UNIT))
    assert read == f'{{"unit": "{UNIT}", "proof": {proof_text(json.loads(read)["proof"], "")}}}'

    text = '{"reason":"r"}'
    written = sent(lambda front: front.translate(SIGNER, WALL, text))
    assert written == f'{{"project": "{WALL}", "body": {json.dumps(text)}, "proof": {proof_text(json.loads(written)["proof"], "")}}}'

    looked = sent(lambda front: front.named_unit(SIGNER, WALL, UNIT, ["status", "price"]))
    assert looked == f'{{"project": "{WALL}", "names": ["status", "price"], "proof": {proof_text(json.loads(looked)["proof"], "")}}}'

    act = sent(lambda front: front.act_text(SIGNER, text, Operation.START, "order-42"))
    signed = proof_text(json.loads(act)["proof"], ', "custom": "order-42"')
    assert act == f'{{"body": {json.dumps(text)}, "hash": "{to_base64(body_hash(text))}", "proof": {signed}}}'


def test_a_deploys_body_and_a_validations_are_the_fields_in_the_order_written_here() -> None:
    texts: list[str] = []
    answering = DeployFront([(200, deploy_answer(done=True)), (200, deploy_answer(done=True))])

    def recording(request: httpx.Request) -> httpx.Response:
        if request.method == "POST":
            texts.append(request.content.decode("utf-8"))
        return answering(request)

    db = connect(recording)
    db.deploy(DEFINITIONS, "sandbox", "the first release")
    db.validate_definitions(DEFINITIONS)
    deployed, validated = (json.loads(text) for text in texts)
    head = f'{{"definitions": {json.dumps(DEFINITIONS)}, "environment": "sandbox", "wall": "{ENV_WALL}", '
    for text, body, tail in (
        (texts[0], deployed, '"acts": [], "ends_kinds": true, "reason": "the first release"}'),
        (texts[1], validated, '"acts": [], "ends_kinds": false}'),
    ):
        assert text == f'{head}"project_proof": {json.dumps(body["project_proof"])}, "wall_proof": {json.dumps(body["wall_proof"])}, {tail}'
        for name in ("project_proof", "wall_proof"):
            assert list(body[name]) == ["id", "origin", "agent", "action", "key", "signature"]
