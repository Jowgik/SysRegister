"""The proof of a wall's operations routes (contract 16; defects.md row 116).

`operation_hash` is `Asked::request` (crates/contract/src/wire.rs:470-479), byte for byte, for each of the seven routes, and each client
call sends the proof of that hash over the exact target and body it sends, read back by an httpx mock transport (no front, no database,
no network).

How the expected digests were made: no Rust toolchain is installed on this machine and builds run only on a Spot box (working_style.md
rule 26), so the Rust test that would write them (a `crates/cli/tests` file beside bytes.rs, outside this lane's paths) is not run here.
They were computed by a Python script that imports no SDK code: it writes the leaf's input from the Rust source alone, the Command
domain's tag 0x14 (crates/base/src/leaf.rs:59), then the six fields `Asked::request` names (wire.rs:471-478), each fed as
leaf.rs:100-130 feeds it (Text: 0x06, a 4-byte big-endian length, the UTF-8; Int: 0x04, 8 bytes big-endian; Id: 0x01, 16 bytes;
Bytes: 0x07, a 4-byte big-endian length, the bytes), with the numbers of wire.rs:410-414 (Acts 16 to Verify 20) and READ_TAG
"jowgik.front.read.1", and took hashlib's sha256 of it. The TypeScript SDK's test (sdk/typescript/test/ops-proof.test.ts) holds the
same digests.
"""

from __future__ import annotations

import json
from collections.abc import Callable
from dataclasses import dataclass
from typing import TypeVar

import httpx
import pytest
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

from sysregister.claim import Claim, NoCustomKey, Signer, message
from sysregister.client import Front
from sysregister.errors import SregRefusal, WireError
from sysregister.ids import parse_id
from sysregister.key import OriginKey, Place
from sysregister.octets import from_base64, to_base64, to_hex
from sysregister.ops import NO_FILTER, ActsFilter, acts_query
from sysregister.wire import (
    OP_ACTS_OF,
    OP_ADD_READINESS_RUN,
    OP_ADD_WEBHOOK,
    OP_EXPORTS,
    OP_READINESS_RUNS,
    OP_VERIFY,
    OP_WEBHOOKS,
    PROOF_HEADER,
    WallOperation,
    operation_hash,
)

WALL = parse_id("01950000-0000-7000-8000-000000000001")
SUBJECT = parse_id("01950000-0000-7000-8000-000000000002")
PLACE = Place(
    organization=WALL,
    origin=parse_id("01950000-0000-7000-8000-000000000003"),
    key_id=parse_id("01950000-0000-7000-8000-000000000004"),
    agent=parse_id("01950000-0000-7000-8000-000000000005"),
)
KEY = OriginKey(bytes([7] * 32))
SIGNER = Signer(KEY, PLACE)
BASE = f"/v1/walls/{WALL}"
FILTERED = f"{BASE}/acts?agent={SUBJECT}&code=JG1213&from=2026-12-01T00%3A00%3A00Z&to=2026-12-31T23%3A59%3A59Z"
FULL_FILTER = ActsFilter(agent=SUBJECT, code="JG1213", since="2026-12-01T00:00:00Z", until="2026-12-31T23:59:59Z")


@dataclass(frozen=True)
class Case:
    operation: WallOperation
    target: str
    body: str
    """The body's exact text, empty for a GET (the front hashes a GET's empty body)."""
    digest: str
    """sha256 of the leaf input `Asked::request` writes for this route, wall, target and body, made as the module says."""


ACTS_PLAIN = Case(OP_ACTS_OF, f"{BASE}/acts", "", "4980f6ba82d5c6d9dd85d230b2cfae4bc99e14910fb9c381516e690bf85756ac")
ACTS_FILTERED = Case(OP_ACTS_OF, FILTERED, "", "588f0de30141684386aafeaf9f6eee371cabca312e6cfa98e112a5bd348c40bc")
WEBHOOKS = Case(OP_WEBHOOKS, f"{BASE}/webhooks", "", "832138bb22f9d30836d4f53070f952c10474460cacac061b883ac4cad2c6c236")
ADD_WEBHOOK = Case(OP_ADD_WEBHOOK, f"{BASE}/webhooks", '{"url":"https://example.com/hook"}', "f072dc4b6d13097473eb9adcd2f96427e7cc6698e2bc791c2e8006983281e042")
READINESS_RUNS = Case(OP_READINESS_RUNS, f"{BASE}/readiness-runs", "", "6a9aad9c9518c1c01a3ee624c6289c31cf3f78fc33132e8a637dab5ccf7e89f1")
ADD_READINESS_RUN = Case(OP_ADD_READINESS_RUN, f"{BASE}/readiness-runs", '{"version":1}', "d3e56870200a308856d3900fa5b770ec8d0f5c7d29b066560d42c01828c92a78")
EXPORTS = Case(OP_EXPORTS, f"{BASE}/exports", "{}", "2d2eac5ecb3fd0f9602d9e5d8065355952890147a75b6227c3ede02bf44fd7b3")
VERIFY = Case(OP_VERIFY, f"{BASE}/verify", '{"kind":"act","id":"' + SUBJECT + '"}', "bd7bb9f21f78459fa2548447b356bfdf0d5dcffb16428fb84663b7ab0c367e81")
CASES = (ACTS_PLAIN, ACTS_FILTERED, WEBHOOKS, ADD_WEBHOOK, READINESS_RUNS, ADD_READINESS_RUN, EXPORTS, VERIFY)


def test_the_hash_of_each_operations_route_is_the_bytes_asked_request_makes() -> None:
    for each in CASES:
        assert to_hex(operation_hash(each.operation, WALL, each.target, each.body.encode("utf-8"))) == each.digest, f"{each.operation.route.method} {each.target}"


def test_the_acts_filter_is_written_as_the_front_reads_it_and_no_filter_writes_no_query() -> None:
    assert acts_query(NO_FILTER) is None
    assert f"{BASE}/acts?{acts_query(FULL_FILTER)}" == FILTERED


def test_a_changed_method_target_body_wall_or_route_asks_another_hash() -> None:
    sent = b'{"url":"https://example.com/hook"}'
    held = operation_hash(OP_ADD_WEBHOOK, WALL, f"{BASE}/webhooks", sent)
    others = [
        operation_hash(OP_WEBHOOKS, WALL, f"{BASE}/webhooks", sent),
        operation_hash(OP_ADD_WEBHOOK, WALL, f"{BASE}/webhooks?x=1", sent),
        operation_hash(OP_ADD_WEBHOOK, WALL, f"{BASE}/webhooks", b'{"url": "https://example.com/hook"}'),
        operation_hash(OP_ADD_WEBHOOK, SUBJECT, f"{BASE}/webhooks", sent),
        operation_hash(OP_ADD_READINESS_RUN, WALL, f"{BASE}/webhooks", sent),
    ]
    for other in others:
        assert other != held


def proves(proof: dict[str, str], digest: bytes) -> None:
    """The proof is the fixed key's Ed25519 signature, checked by the cryptography package, over a claim of the fixed place that asks `digest`."""
    claim = Claim(WALL, parse_id(proof["id"]), parse_id(proof["origin"]), parse_id(proof["agent"]), parse_id(proof["action"]), digest, NoCustomKey())
    assert claim.origin == PLACE.origin and claim.agent == PLACE.agent and parse_id(proof["key"]) == PLACE.key_id and "custom" not in proof
    Ed25519PublicKey.from_public_bytes(KEY.public_bytes).verify(from_base64(proof["signature"]), message(claim, PLACE.key_id))


T = TypeVar("T")


def scripted(status: int, answer: object, call: Callable[[Front], T]) -> tuple[httpx.Request, T]:
    """Runs `call` against a mock transport that answers `status` and `answer`, and gives back the one request sent."""
    seen: list[httpx.Request] = []

    def front(request: httpx.Request) -> httpx.Response:
        seen.append(request)
        return httpx.Response(status, json=answer)

    result = call(Front("http://front.invalid", client=httpx.Client(transport=httpx.MockTransport(front))))
    assert len(seen) == 1
    return seen[0], result


def sent_as(request: httpx.Request, each: Case) -> None:
    """The request seen is the case's, and its proof signs the case's digest."""
    assert request.method == each.operation.route.method
    assert request.url.raw_path.decode("ascii") == each.target
    assert request.content.decode("utf-8") == each.body
    proves(json.loads(request.headers[PROOF_HEADER]), bytes.fromhex(each.digest))


ACT_ROW: dict[str, object] = {"id": SUBJECT, "at": "2026-12-16T00:00:00Z", "agent": PLACE.agent, "outcome": "refused", "code": "JG1213", "words": "w", "next": "n", "called": None, "operation": None, "operations": []}


def test_acts_of_sends_the_filtered_target_with_its_proof_and_reads_each_act() -> None:
    accepted = {**ACT_ROW, "outcome": "accepted", "code": None, "words": "", "next": ""}
    request, listed = scripted(200, {"acts": [ACT_ROW, accepted], "next": ""}, lambda front: front.acts_of(SIGNER, FULL_FILTER))
    sent_as(request, ACTS_FILTERED)
    assert [(act.outcome, act.code) for act in listed.acts] == [("refused", "JG1213"), ("accepted", None)]
    plain, _ = scripted(200, {"acts": [], "next": ""}, lambda front: front.acts_of(SIGNER, NO_FILTER))
    sent_as(plain, ACTS_PLAIN)
    with pytest.raises(WireError):
        scripted(200, {"acts": [{**ACT_ROW, "outcome": "applied"}]}, lambda front: front.acts_of(SIGNER, NO_FILTER))


def test_webhooks_and_add_webhook_send_their_proofs_and_read_each_endpoint() -> None:
    delivery = {"at": "2026-12-16T00:00:00Z", "outcome": "failed", "httpStatus": None, "attempts": 2}
    hook: dict[str, object] = {"id": SUBJECT, "url": "https://example.com/hook", "signingKeyId": PLACE.key_id, "deliveries": [delivery]}
    request, listed = scripted(200, {"webhooks": [hook]}, lambda front: front.webhooks(SIGNER))
    sent_as(request, WEBHOOKS)
    assert listed.webhooks[0].deliveries[0].http_status is None
    added_request, added = scripted(200, {**hook, "deliveries": []}, lambda front: front.add_webhook(SIGNER, "https://example.com/hook"))
    sent_as(added_request, ADD_WEBHOOK)
    assert added.signing_key_id == PLACE.key_id


def test_readiness_runs_and_add_readiness_run_send_their_proofs_and_read_each_run() -> None:
    run: dict[str, object] = {"id": SUBJECT, "version": 1, "openedAt": "2026-12-16T00:00:00Z", "closedAt": None, "checks": [{"number": 4, "outcome": "failed", "words": "Not measured"}]}
    request, listed = scripted(200, {"runs": [run]}, lambda front: front.readiness_runs(SIGNER))
    sent_as(request, READINESS_RUNS)
    assert listed.runs[0].closed_at is None
    added_request, added = scripted(200, run, lambda front: front.add_readiness_run(SIGNER, 1))
    sent_as(added_request, ADD_READINESS_RUN)
    assert added.checks[0].outcome == "failed"


def test_export_wall_sends_the_empty_object_with_its_proof_and_the_fronts_jg1595_is_a_refusal() -> None:
    refused = {"code": "JG1595", "says": "The export of a wall to plain Postgres is not built.", "next": "Ask Jowgik for the export route when its design lands."}
    with pytest.raises(SregRefusal) as failure:
        scripted(501, refused, lambda front: front.export_wall(SIGNER))
    assert failure.value.code == "JG1595" and failure.value.status == 501
    request, _ = scripted(200, {"id": SUBJECT, "madeAt": "2026-12-16T00:00:00Z", "tables": [], "download": "d"}, lambda front: front.export_wall(SIGNER))
    sent_as(request, EXPORTS)


def test_verify_sends_the_subject_with_its_proof_and_reads_the_heads_32_bytes() -> None:
    root = bytes([9] * 32)
    answer: dict[str, object] = {"kind": "act", "id": SUBJECT, "headSealedAt": "2026-12-16T00:00:00Z", "headRoot": to_base64(root), "holds": True, "words": "under"}
    request, checked = scripted(200, answer, lambda front: front.verify(SIGNER, "act", SUBJECT))
    sent_as(request, VERIFY)
    assert checked.head_root == root
    with pytest.raises(WireError):
        scripted(200, {**answer, "headRoot": to_base64(bytes(31))}, lambda front: front.verify(SIGNER, "act", SUBJECT))
    with pytest.raises(WireError):
        scripted(200, {**answer, "kind": "unit"}, lambda front: front.verify(SIGNER, "act", SUBJECT))


def test_the_seven_operations_routes_are_the_routes_the_sdk_lists() -> None:
    listed = sorted({f"{each.operation.route.method} {each.operation.route.path}" for each in CASES})
    assert listed == [
        "GET /v1/products/{product}/walls/{wall}/acts",
        "GET /v1/products/{product}/walls/{wall}/readiness-runs",
        "GET /v1/products/{product}/walls/{wall}/webhooks",
        "POST /v1/products/{product}/walls/{wall}/exports",
        "POST /v1/products/{product}/walls/{wall}/readiness-runs",
        "POST /v1/products/{product}/walls/{wall}/verify",
        "POST /v1/products/{product}/walls/{wall}/webhooks",
    ]
