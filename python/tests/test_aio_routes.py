"""The async client covers every route the blocking client covers, with the same request byte for byte and the same typed refusal.

Each call is made by both clients against one fake front, with the ids their claims are issued under counted from the same start: Ed25519
signs the same bytes to the same signature, so a request that differs in its method, path, headers, proof or body is seen.
"""

from __future__ import annotations

import asyncio
import inspect
import json
from collections.abc import Callable
from dataclasses import dataclass

import httpx
import pytest

from sysregister import routes
from sysregister.acts import Acts, AsyncActs
from sysregister.aio import AsyncFront, platform as async_platform
from sysregister.claim import Signer
from sysregister.client import Front, FrontCalls
from sysregister.command import Operation, sign_command
from sysregister.developer import KindCalls, KindClient, Sreg, SregCalls
from sysregister.errors import SregRefusal
from sysregister.grants import AgentCalls, Agents, GrantCalls, Grants
from sysregister.ids import Id, issue_id, parse_id
from sysregister.key import OriginKey, Place
from sysregister.keyfile import KeyFile
from sysregister.money import Ledger, LedgerCalls
from sysregister.moves import Move, entry_content
from sysregister.nodes import NodeCalls, NodeClient
from sysregister.octets import to_base64
from sysregister.ops import NO_FILTER
from sysregister.platform import Platform, PlatformCalls, platform
from sysregister.routes import Route
from sysregister.secretkey import SecretKey
from tests.test_developer import ENV_AGENT, ENV_WALL, KEY, ORIGIN, SECRET_TEXT, SEED, WALL, place_answer
from tests.test_platform import DEVELOPER, ORGANIZATION, PLATFORM_ACTION, PLATFORM_AGENT, PLATFORM_ORIGIN, PLATFORM_WALL, PORTAL_KEY, PORTAL_PUBLIC, PORTAL_SEED, PRODUCT, PROJECT, SANDBOX

SECRET = SecretKey.parse(SECRET_TEXT)
SIGNER = Signer(OriginKey(SEED), Place(ENV_WALL, ORIGIN, KEY, ENV_AGENT))
SUBJECT = issue_id()
COMMAND = sign_command(SIGNER, entry_content("pays", WALL, [Move("KRW", 1000, SUBJECT, issue_id())]), "one")

FRONT_CALLS: tuple[tuple[str, tuple[object, ...]], ...] = (
    ("checked_contract_version", ()),
    ("platform_ids", ()),
    ("place", (SECRET,)),
    ("sign_in", (ENV_WALL, {"publishable": "pub-1"}, "https://app.example")),
    ("act_text", (SIGNER, "{}", Operation.START, "one")),
    ("act", (ENV_WALL, COMMAND)),
    ("kinds", (SIGNER,)),
    ("kind_version", (SIGNER, "Note", "entity")),
    ("operation_version", (SIGNER, "Pay")),
    ("node_members", (SIGNER, SUBJECT)),
    ("deploy", (WALL, {"definitions": "{}"})),
    ("portal", (routes.PRODUCTS_OF, "/v1/platform/products?organization=x", SIGNER, SUBJECT, None)),
    ("translate", (SIGNER, WALL, "{}")),
    ("named_unit", (SIGNER, WALL, SUBJECT, ["status"])),
    ("units_of", (SIGNER, "Note")),
    ("units_queried", (SIGNER, "Note", "{}")),
    ("read_facts", (SIGNER, SUBJECT)),
    ("outcome", (SIGNER, SUBJECT)),
    ("replay", (SIGNER,)),
    ("head", (SIGNER, 1)),
    ("unit_versions", (SIGNER, SUBJECT)),
    ("acts_of", (SIGNER, NO_FILTER)),
    ("webhooks", (SIGNER,)),
    ("add_webhook", (SIGNER, "https://example.com/hook")),
    ("readiness_runs", (SIGNER,)),
    ("add_readiness_run", (SIGNER, 1, 0)),
    ("export_wall", (SIGNER,)),
    ("verify", (SIGNER, "act", SUBJECT)),
    ("reserve_effect", (SIGNER, "op-1")),
    ("confirm_effect", (SIGNER, "op-1")),
    ("release_effect", (SIGNER, "op-1")),
    ("reconcile_effect", (SIGNER, "op-1")),
    ("kind_declaring", (SIGNER, "Note")),
)

PLATFORM_CALLS: tuple[tuple[str, tuple[object, ...]], ...] = (
    ("issue_wall", ("sandbox",)),
    ("start_developer", ("dev@example.test", "Acme")),
    ("add_product", (DEVELOPER, ORGANIZATION, "Shop", PROJECT)),
    ("new_key", (PRODUCT, DEVELOPER, "sandbox", "a key", "a test key", "service", "read-write")),
    ("add_live", (PRODUCT, DEVELOPER, SANDBOX)),
    ("add_member", (PRODUCT, DEVELOPER, SANDBOX)),
    ("delete_product", (PRODUCT, DEVELOPER)),
    ("products_of", (ORGANIZATION,)),
    ("keys_of", (PRODUCT,)),
    ("telemetry", ()),
    ("operations", ("2026-12-01T00:00:00Z", "2026-12-31T23:59:59Z")),
    ("start_invited_developer", (ORGANIZATION, "dev@example.test")),
    ("rename_product", (PRODUCT, DEVELOPER, "Shop two")),
    ("stop_product", (PRODUCT, DEVELOPER)),
    ("restore_product", (PRODUCT, DEVELOPER)),
    ("remove_member", (PRODUCT, SUBJECT, DEVELOPER)),
    ("admin_stop_product", (PRODUCT, SUBJECT, "a policy violation")),
    ("admin_restore_product", (PRODUCT, SUBJECT, "an admin's order")),
    ("admin_delete_product", (PRODUCT, SUBJECT, "a policy violation")),
    ("admin_rollback_product", (PRODUCT, SUBJECT, "an admin's order")),
    ("found_wall", (PROJECT, {"command": "AA=="})),
    ("end_key", (PRODUCT, SUBJECT, DEVELOPER)),
)


@dataclass(frozen=True)
class Sent:
    """One request as the front received it."""

    method: str
    target: str
    headers: tuple[tuple[str, str], ...]
    content: bytes


@dataclass(frozen=True)
class Made:
    """What one call sent and how it was refused."""

    sent: tuple[Sent, ...]
    refused: tuple[object, ...]


class FakeFront:
    """It answers a key's place with the product of its walls and the platform with its ids, and refuses every other request."""

    def __init__(self, answers_setup: bool) -> None:
        self.answers_setup = answers_setup
        self.sent: list[Sent] = []

    def __call__(self, request: httpx.Request) -> httpx.Response:
        if self.answers_setup:
            if request.url.path.endswith("/place"):
                return httpx.Response(200, json={**place_answer(), "product": PRODUCT})
            return httpx.Response(200, json={"wall": PLATFORM_WALL, "origin": PLATFORM_ORIGIN, "agent": PLATFORM_AGENT, "action": PLATFORM_ACTION, "key": PORTAL_KEY})
        self.sent.append(Sent(request.method, request.url.raw_path.decode("ascii"), tuple(sorted(request.headers.items())), request.content))
        return httpx.Response(409, json={"code": "JG0900", "says": "the front refuses", "next": "ask again"})


def counted(monkeypatch: pytest.MonkeyPatch) -> None:
    """The ids of the claims from here on are 1, 2, 3 and so on."""
    issued = iter(range(1, 1_000))

    def next_id() -> Id:
        return parse_id(f"01950000-0000-7000-8000-{next(issued):012x}")

    monkeypatch.setattr("sysregister.client.issue_id", next_id)
    monkeypatch.setattr("sysregister.claim.issue_id", next_id)


def refusal_in(raised: SregRefusal) -> tuple[object, ...]:
    return (raised.code, raised.status, raised.came, raised.words, raised.cause, raised.place)


def by_blocking(monkeypatch: pytest.MonkeyPatch, name: str, given: tuple[object, ...]) -> Made:
    fake = FakeFront(answers_setup=True)
    client = httpx.Client(transport=httpx.MockTransport(fake))
    front = Front("http://front.test", client)
    front.place(SECRET)
    held = platform("http://front.test", portal_key(), client) if name in dict(PLATFORM_CALLS) else front
    fake.answers_setup = False
    counted(monkeypatch)
    with pytest.raises(SregRefusal) as raised:
        getattr(held, name)(*given)
    return Made(tuple(fake.sent), refusal_in(raised.value))


def by_awaiting(monkeypatch: pytest.MonkeyPatch, name: str, given: tuple[object, ...]) -> Made:
    fake = FakeFront(answers_setup=True)

    async def run() -> Made:
        async with httpx.AsyncClient(transport=httpx.MockTransport(fake)) as client:
            front = AsyncFront("http://front.test", client)
            await front.place(SECRET)
            held = await async_platform("http://front.test", portal_key(), client) if name in dict(PLATFORM_CALLS) else front
            fake.answers_setup = False
            counted(monkeypatch)
            with pytest.raises(SregRefusal) as raised:
                await getattr(held, name)(*given)
            return Made(tuple(fake.sent), refusal_in(raised.value))

    return asyncio.run(run())


def portal_key() -> KeyFile:
    return KeyFile.parse(
        "portal", json.dumps({"secret": to_base64(PORTAL_SEED), "public": to_base64(PORTAL_PUBLIC), "origin": SUBJECT, "id": SUBJECT, "walls": {}})
    )


def route_of(sent: Sent) -> Route:
    """The generated route a request was sent to: the one of its method whose path it fills, the fewest ids filled."""
    asked = sent.target.split("?")[0].split("/")
    fits: list[tuple[int, Route]] = []
    for route in every_route():
        parts = route.path.split("/")
        filled = [part for part in parts if part.startswith("{")]
        if route.method == sent.method and len(parts) == len(asked) and all(part == each or part.startswith("{") for part, each in zip(parts, asked)):
            fits.append((len(filled), route))
    return min(fits, key=lambda fit: fit[0])[1]


def every_route() -> list[Route]:
    return [held for held in vars(routes).values() if isinstance(held, Route)]


@pytest.mark.parametrize(("name", "given"), [*FRONT_CALLS, *PLATFORM_CALLS], ids=lambda value: value if isinstance(value, str) else "")
def test_a_call_sends_the_same_bytes_and_raises_the_same_refusal_on_both_clients(monkeypatch: pytest.MonkeyPatch, name: str, given: tuple[object, ...]) -> None:
    blocking, awaiting = by_blocking(monkeypatch, name, given), by_awaiting(monkeypatch, name, given)
    assert len(blocking.sent) == 1
    assert awaiting == blocking
    assert blocking.refused[:2] == ("JG0900", 409)


def test_the_async_client_covers_every_route_the_blocking_client_covers(monkeypatch: pytest.MonkeyPatch) -> None:
    calls = [*FRONT_CALLS, *PLATFORM_CALLS]
    blocking = {route_of(sent) for name, given in calls for sent in by_blocking(monkeypatch, name, given).sent}
    awaiting = {route_of(sent) for name, given in calls for sent in by_awaiting(monkeypatch, name, given).sent}
    assert awaiting == blocking
    assert len(every_route()) == 68
    assert len(awaiting) == 50, "17 routes and 11 wall operations of client.py, 22 of platform.py"


def public(of: type[object]) -> set[str]:
    return {name for name, held in vars(of).items() if callable(held) and not name.startswith("_")}


def test_every_call_of_the_front_and_the_platform_is_among_the_calls_compared() -> None:
    assert public(Front) - {"close", "path_of"} == {name for name, _ in FRONT_CALLS}
    assert public(Platform) - {"add_member_when_sealed"} == {name for name, _ in PLATFORM_CALLS}


@pytest.mark.parametrize(
    ("blocking", "awaiting"),
    [(Front, FrontCalls), (Sreg, SregCalls), (KindClient, KindCalls), (NodeClient, NodeCalls), (Grants, GrantCalls), (Agents, AgentCalls), (Ledger, LedgerCalls), (Platform, PlatformCalls), (Acts, AsyncActs)],
    ids=lambda of: of.__name__,
)
def test_every_method_of_a_blocking_client_is_on_the_async_one_with_the_same_parameters_and_words(blocking: type[object], awaiting: type[object]) -> None:
    for name in public(blocking):
        one: Callable[..., object] = getattr(blocking, name)
        other: Callable[..., object] = getattr(awaiting, name)
        assert list(inspect.signature(one).parameters.values()) == list(inspect.signature(other).parameters.values()), name
        assert one.__doc__ == other.__doc__, name
