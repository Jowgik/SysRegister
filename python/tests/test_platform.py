"""The platform client against a fake front: the portal's proof, the product's keys read once and shown nowhere, and the answers outside the contract.

The fake front checks what a real one checks of a platform request: the proof is the portal key's signature over the leaf of the claim, which
names the platform wall, the portal's origin, agent and key and the platform's own action, and whose payload is the hash of the request's
method, its path with its query and its body's bytes (crates/front/src/lib.rs `portal_proven`). The answers are the contract's
(crates/front/src/platform.rs, keys.rs).
"""

from __future__ import annotations

import base64
import json
from dataclasses import dataclass, field

import httpx
import pytest
from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

import sysregister
from sysregister.claim import Claim, NoCustomKey, message
from sysregister.errors import SregRefusal, WireError
from sysregister.ids import Id, id_bytes, issue_id, parse_id
from sysregister.key import OriginKey
from sysregister.keyfile import KeyFile
from sysregister.octets import from_base64, to_base64
from sysregister.platform import MemberJoined, MemberRefusedAfterWaiting, Platform
from sysregister.secretkey import SECRET_PREFIX, SecretKey
from sysregister.wire import request_hash

PORTAL_SEED = bytes(range(50, 82))
PORTAL_PUBLIC = OriginKey(PORTAL_SEED).public_bytes
PLATFORM_WALL, PLATFORM_ORIGIN, PLATFORM_AGENT, PLATFORM_ACTION, PORTAL_KEY = (issue_id() for _ in range(5))
PROJECT, LIVE, SANDBOX, DEVELOPER, ORGANIZATION, PRODUCT = (issue_id() for _ in range(6))


def layout(prefix: str, seed: bytes, key: Id) -> str:
    raw = seed + id_bytes(PROJECT) + id_bytes(issue_id()) + id_bytes(key)
    return prefix + base64.urlsafe_b64encode(raw).decode("ascii").rstrip("=")


SANDBOX_KEY, PRODUCTION_KEY = issue_id(), issue_id()
SANDBOX_SECRET = layout(SECRET_PREFIX, bytes(range(1, 33)), SANDBOX_KEY)
PRODUCTION_SECRET = layout(SECRET_PREFIX, bytes(range(2, 34)), PRODUCTION_KEY)


def keys_answer() -> dict[str, object]:
    return {
        "sandbox": {
            "key": SANDBOX_KEY,
            "name": "sandbox service",
            "key_name": "sreg_key_test_abcdefghijklmnopqrstuvwx",
            "reason": "a test key",
            "developer": DEVELOPER,
            "tag": "service",
            "role": "read-write",
            "environment": "sandbox",
            "secret": SANDBOX_SECRET,
        },
        "production": {
            "key": PRODUCTION_KEY,
            "name": "production service",
            "key_name": "sreg_key_prod_abcdefghijklmnopqrstuvwx",
            "reason": "a test key",
            "developer": DEVELOPER,
            "tag": "service",
            "role": "read-write",
            "environment": "production",
            "secret": PRODUCTION_SECRET,
        },
    }


def product_answer(with_keys: bool, live: bool = False) -> dict[str, object]:
    answer: dict[str, object] = {
        "product": PRODUCT,
        "name": "Shop",
        "project_wall": PROJECT,
        "live_wall": LIVE if live else None,
        "sandbox_wall": None,
        "foundings": {"project": issue_id(), "live": issue_id() if live else None, "sandbox": None},
    }
    if with_keys:
        answer["keys"] = keys_answer()
    return answer


def checked(request: httpx.Request) -> None:
    """The proof of a platform request holds: the portal's signature over the claim naming the platform, the hash of this very request."""
    proof = json.loads(request.headers["jowgik-proof"])
    target = request.url.raw_path.decode("ascii")
    payload = request_hash(request.method, target, request.content)
    claim = Claim(PLATFORM_WALL, parse_id(proof["id"]), parse_id(proof["origin"]), parse_id(proof["agent"]), parse_id(proof["action"]), payload, NoCustomKey())
    assert (claim.origin, claim.agent, claim.action) == (PLATFORM_ORIGIN, PLATFORM_AGENT, PLATFORM_ACTION)
    assert parse_id(proof["key"]) == PORTAL_KEY
    Ed25519PublicKey.from_public_bytes(PORTAL_PUBLIC).verify(from_base64(proof["signature"]), message(claim, PORTAL_KEY))


@dataclass
class Front:
    with_keys: bool = False
    refuse_members: int = 0
    seen: list[httpx.Request] = field(default_factory=list)
    keys_made: list[dict[str, object]] = field(default_factory=list)

    def __call__(self, request: httpx.Request) -> httpx.Response:
        self.seen.append(request)
        path = request.url.path
        if request.method == "GET" and path == "/v1/platform":
            return httpx.Response(
                200, json={"wall": PLATFORM_WALL, "origin": PLATFORM_ORIGIN, "agent": PLATFORM_AGENT, "action": PLATFORM_ACTION, "key": PORTAL_KEY}
            )
        checked(request)
        if request.method == "POST" and path == "/v1/walls":
            return httpx.Response(200, json={"wall": PROJECT, "environment": json.loads(request.content)["environment"]})
        if request.method == "POST" and path == "/v1/platform/developer":
            return httpx.Response(200, json={"developer": DEVELOPER, "organization": ORGANIZATION, "membership": issue_id()})
        if request.method == "POST" and path == "/v1/platform/products":
            return httpx.Response(200, json=product_answer(self.with_keys))
        if request.method == "POST" and path == f"/v1/platform/products/{PRODUCT}/keys":
            body = json.loads(request.content)
            self.keys_made.append(body)
            if body.get("developer") != DEVELOPER:
                return httpx.Response(409, json={"code": "JG1539", "says": "another developer holds the keys", "next": "ask the holder"})
            environment = body.get("environment")
            if environment not in ("sandbox", "production"):
                return httpx.Response(400, json={"code": "JG0400"})
            return httpx.Response(200, json=keys_answer()[str(environment)])
        if request.method == "POST" and path == f"/v1/platform/products/{PRODUCT}/live":
            return httpx.Response(200, json={"product": PRODUCT, "live_wall": LIVE, "founding": issue_id()})
        if request.method == "POST" and path == f"/v1/platform/products/{PRODUCT}/members":
            if self.refuse_members > 0:
                self.refuse_members -= 1
                return httpx.Response(409, json={"code": "JG1530", "says": "the project's Agent kind is not sealed", "next": "ask again"})
            return httpx.Response(200, json={"product": PRODUCT, "developer": DEVELOPER, "sandbox_wall": SANDBOX, "founding": issue_id()})
        if request.method == "GET" and path == "/v1/platform/products":
            assert request.url.params["organization"] == ORGANIZATION
            listed = {"product": PRODUCT, "name": {"stated": to_base64(b"Shop")}, "project_wall": {"stated": to_base64(b"p")}, "live_wall": {"unstated": True}}
            return httpx.Response(200, json={"organization": ORGANIZATION, "products": [listed]})
        return httpx.Response(404, json={"code": "JG0404"})


def portal(front: Front) -> Platform:
    file = KeyFile.parse(
        "portal",
        json.dumps({"secret": to_base64(PORTAL_SEED), "public": to_base64(PORTAL_PUBLIC), "origin": issue_id(), "id": issue_id(), "walls": {}}),
    )
    return sysregister.platform("http://front.test", file, client=httpx.Client(transport=httpx.MockTransport(front)))


def test_a_wall_is_issued_on_the_portals_proof_over_the_request() -> None:
    assert portal(Front()).issue_wall("sandbox") == PROJECT


def test_a_product_made_with_no_key_of_the_developers_returns_no_keys() -> None:
    front = Front()
    made = portal(front).add_product(DEVELOPER, ORGANIZATION, "Shop", PROJECT)
    assert made.product == PRODUCT and made.project_wall == PROJECT and made.live_wall is None
    assert made.keys is None
    sent = json.loads(front.seen[-1].content)
    assert sent == {"developer": DEVELOPER, "organization": ORGANIZATION, "name": "Shop", "project": {"wall": PROJECT}}


def test_a_product_creation_answer_that_names_keys_is_still_read() -> None:
    made = portal(Front(with_keys=True)).add_product(DEVELOPER, ORGANIZATION, "Shop", PROJECT)
    assert made.keys is not None
    assert made.keys.sandbox.secret.key.public_bytes == SecretKey.parse(SANDBOX_SECRET).key.public_bytes
    assert made.keys.production.environment == "production"


def test_new_key_posts_its_environment_developer_and_metadata_and_returns_the_secret_once() -> None:
    front = Front()
    issued = portal(front).new_key(PRODUCT, DEVELOPER, "sandbox", "sandbox service", "a test key", "service", "read-write")
    assert front.keys_made == [
        {
            "developer": DEVELOPER,
            "environment": "sandbox",
            "name": "sandbox service",
            "reason": "a test key",
            "tag": "service",
            "role": "read-write",
        }
    ]
    assert (issued.key, issued.name, issued.key_name, issued.reason, issued.developer, issued.tag, issued.role) == (
        SANDBOX_KEY,
        "sandbox service",
        "sreg_key_test_abcdefghijklmnopqrstuvwx",
        "a test key",
        DEVELOPER,
        "service",
        "read-write",
    )
    assert issued.environment == "sandbox" and issued.secret.wall == PROJECT and issued.secret.key_id == SANDBOX_KEY
    assert issued.secret.key.public_bytes == SecretKey.parse(SANDBOX_SECRET).key.public_bytes
    production = portal(Front()).new_key(PRODUCT, DEVELOPER, "production", "production service", "a test key", "service", "read-write")
    assert production.environment == "production" and production.key == PRODUCTION_KEY


def test_no_secret_is_in_any_repr_of_a_product_made_or_a_key_made() -> None:
    made = portal(Front(with_keys=True)).add_product(DEVELOPER, ORGANIZATION, "Shop", PROJECT)
    issued = portal(Front()).new_key(PRODUCT, DEVELOPER, "sandbox", "sandbox service", "a test key", "service", "read-write")
    shown = repr(made) + str(made) + repr(issued) + str(issued)
    for text in (SANDBOX_SECRET, PRODUCTION_SECRET):
        assert text not in shown
        assert text[len(SECRET_PREFIX) :] not in shown
    assert "redacted" in shown


def test_an_answer_with_no_keys_gives_none_and_never_a_default() -> None:
    made = portal(Front(with_keys=False)).add_product(DEVELOPER, ORGANIZATION, "Shop", PROJECT)
    assert made.keys is None


def test_a_new_key_answered_with_no_secret_is_a_wire_error_naming_it() -> None:
    class Short(Front):
        def __call__(self, request: httpx.Request) -> httpx.Response:
            if request.url.path == f"/v1/platform/products/{PRODUCT}/keys" and request.method == "POST":
                broken = keys_answer()["sandbox"]
                assert isinstance(broken, dict)
                del broken["secret"]
                return httpx.Response(200, json=broken)
            return super().__call__(request)

    with pytest.raises(WireError, match="secret"):
        portal(Short()).new_key(PRODUCT, DEVELOPER, "sandbox", "sandbox service", "a test key", "service", "read-write")


def test_a_developer_who_does_not_hold_the_keys_is_refused_with_the_fronts_code() -> None:
    with pytest.raises(SregRefusal) as refused:
        portal(Front()).new_key(PRODUCT, issue_id(), "sandbox", "sandbox service", "a test key", "service", "read-write")
    assert refused.value.code == "JG1539"


def test_an_environment_the_contract_does_not_name_is_a_wire_error() -> None:
    class Odd(Front):
        def __call__(self, request: httpx.Request) -> httpx.Response:
            if request.url.path == f"/v1/platform/products/{PRODUCT}/keys" and request.method == "POST":
                answer = keys_answer()["sandbox"]
                assert isinstance(answer, dict)
                answer["environment"] = "staging"
                return httpx.Response(200, json=answer)
            return super().__call__(request)

    with pytest.raises(WireError, match="staging"):
        portal(Odd()).new_key(PRODUCT, DEVELOPER, "sandbox", "sandbox service", "a test key", "service", "read-write")


def test_every_platform_call_is_signed_by_the_portal_over_its_own_method_path_and_body() -> None:
    front = Front()
    platform = portal(front)
    platform.start_developer("dev@example.test", "Acme")
    platform.add_product(DEVELOPER, ORGANIZATION, "Shop", PROJECT, live=LIVE, sandbox=SANDBOX)
    platform.add_live(PRODUCT, DEVELOPER, LIVE)
    platform.add_member(PRODUCT, DEVELOPER, SANDBOX)
    platform.new_key(PRODUCT, DEVELOPER, "sandbox", "sandbox service", "a test key", "service", "read-write")
    listed = platform.products_of(ORGANIZATION)
    assert listed.products[0].name == b"Shop" and listed.products[0].live_wall is None
    signed = [each for each in front.seen if "jowgik-proof" in each.headers]
    assert len(signed) == 6
    body = json.loads(signed[1].content)
    assert body["live"] == {"wall": LIVE} and body["sandbox"] == {"wall": SANDBOX}
    key_body = json.loads(signed[4].content)
    assert key_body == {"developer": DEVELOPER, "environment": "sandbox", "name": "sandbox service", "reason": "a test key", "tag": "service", "role": "read-write"}


def test_a_proof_for_another_body_is_not_accepted_by_the_checker() -> None:
    front = Front()
    portal(front).start_developer("dev@example.test", "Acme")
    request = next(each for each in front.seen if each.url.path == "/v1/platform/developer")
    forged = httpx.Request("POST", request.url, headers=request.headers, content=b'{"account":"other","organization":"x"}')
    with pytest.raises(InvalidSignature):
        checked(forged)


def test_a_member_whose_first_calls_are_refused_joins_when_the_front_answers_and_the_outcome_counts_the_calls() -> None:
    front = Front(refuse_members=2)
    outcome = portal(front).add_member_when_sealed(PRODUCT, DEVELOPER, SANDBOX, interval=0.001, timeout=0.01)
    assert isinstance(outcome, MemberJoined) and outcome.calls == 3
    assert outcome.added.sandbox_wall == SANDBOX


def test_a_member_whose_every_call_is_refused_is_the_last_refusal_after_every_call_the_timeout_allows() -> None:
    front = Front(refuse_members=100)
    outcome = portal(front).add_member_when_sealed(PRODUCT, DEVELOPER, SANDBOX, interval=0.001, timeout=0.004)
    assert isinstance(outcome, MemberRefusedAfterWaiting) and outcome.calls == 4
    assert isinstance(outcome.refusal, SregRefusal) and outcome.refusal.code == "JG1530"
