"""The platform's reads on both clients: a product's keys, the front's telemetry and its operations, each request byte for byte with the
portal's proof (`tests.test_platform.checked`), and its answer read by the contract's own types."""

from __future__ import annotations

import asyncio
from collections.abc import Callable, Coroutine

import httpx
import pytest

import sysregister
from sysregister import aio
from sysregister.answers import AgentOperations, CodeCount, EnvironmentOperations, KeyList, ListedKey, PlatformOperations, ProductOperations, Telemetry, WallTelemetry
from sysregister.errors import SregRefusal
from sysregister.ids import parse_id
from tests.test_aio_routes import counted, portal_key
from tests.test_platform import DEVELOPER, PLATFORM_ACTION, PLATFORM_AGENT, PLATFORM_ORIGIN, PLATFORM_WALL, PORTAL_KEY, PRODUCT, SANDBOX, SANDBOX_KEY, checked

NEXT = parse_id("01950000-0000-7000-8000-0000000000aa")
SINCE, UNTIL = "2026-12-01T00:00:00Z", "2026-12-31T23:59:59Z"
WINDOW = "/v1/platform/operations?from=2026-12-01T00%3A00%3A00Z&to=2026-12-31T23%3A59%3A59Z"
KEY_NAME = "sreg_key_test_abcdefghijklmnopqrstuvwx"

KEYS_ANSWER: dict[str, object] = {
    "product": PRODUCT,
    "keys": [
        {"key": SANDBOX_KEY, "name": "a key", "key_name": KEY_NAME, "reason": "a test key", "developer": DEVELOPER, "tag": "service", "role": "write", "environment": "sandbox", "began": 5, "ended": 9},
        {"key": SANDBOX_KEY, "name": None, "key_name": KEY_NAME, "reason": None, "tag": None, "role": None, "environment": "production", "began": 5},
    ],
}
KEYS = KeyList(
    PRODUCT,
    (
        ListedKey(SANDBOX_KEY, "a key", KEY_NAME, "a test key", DEVELOPER, "service", "write", "sandbox", 5, 9),
        ListedKey(SANDBOX_KEY, None, KEY_NAME, None, None, None, None, "production", 5, None),
    ),
)

TELEMETRY_ANSWER: dict[str, object] = {
    "contract": 32,
    "since": 7,
    "walls": [{"wall": SANDBOX, "clients": [], "clientsBeyond": 0, "keys": [], "refusedProofs": [], "requests": [], "routes": []}],
}

OPERATIONS_ANSWER: dict[str, object] = {
    "accepted": 3,
    "refused": 1,
    "total": 4,
    "from": SINCE,
    "to": UNTIL,
    "next": NEXT,
    "codes": [{"code": "JG1213", "acts": 1}],
    "products": [{"product": PRODUCT, "accepted": 3, "refused": 1}],
    "environments": [
        {
            "product": PRODUCT,
            "wall": SANDBOX,
            "environment": "sandbox",
            "accepted": 3,
            "refused": 1,
            "unread": None,
            "agents": [{"agent": DEVELOPER, "accepted": 3, "refused": 1}],
            "agentsBeyond": 0,
            "codes": [{"code": "JG1213", "acts": 1}],
        }
    ],
}

CASES: tuple[tuple[str, tuple[object, ...], str, dict[str, object]], ...] = (
    ("keys_of", (PRODUCT,), f"/v1/platform/products/{PRODUCT}/keys", KEYS_ANSWER),
    ("telemetry", (), "/v1/platform/telemetry", TELEMETRY_ANSWER),
    ("operations", (SINCE, UNTIL), WINDOW, OPERATIONS_ANSWER),
    ("operations", (SINCE, UNTIL, 100, NEXT), f"{WINDOW}&limit=100&after={NEXT}", OPERATIONS_ANSWER),
)


class FakeFront:
    """It answers the platform's ids, and every other request, its portal's proof checked, with `status` and `answer`, keeping it."""

    def __init__(self, status: int, answer: dict[str, object]) -> None:
        self.status = status
        self.answer = answer
        self.sent: list[httpx.Request] = []

    def __call__(self, request: httpx.Request) -> httpx.Response:
        if request.url.path == "/v1/platform":
            return httpx.Response(200, json={"wall": PLATFORM_WALL, "origin": PLATFORM_ORIGIN, "agent": PLATFORM_AGENT, "action": PLATFORM_ACTION, "key": PORTAL_KEY})
        checked(request)
        self.sent.append(request)
        return httpx.Response(self.status, json=self.answer)


def by_blocking(front: FakeFront, name: str, given: tuple[object, ...]) -> object:
    call: Callable[..., object] = getattr(sysregister.platform("http://front.test", portal_key(), httpx.Client(transport=httpx.MockTransport(front))), name)
    return call(*given)


def by_awaiting(front: FakeFront, name: str, given: tuple[object, ...]) -> object:
    async def run() -> object:
        async with httpx.AsyncClient(transport=httpx.MockTransport(front)) as client:
            call: Callable[..., Coroutine[object, object, object]] = getattr(await aio.platform("http://front.test", portal_key(), client), name)
            return await call(*given)

    return asyncio.run(run())


@pytest.mark.parametrize(("name", "given", "target", "answer"), CASES, ids=["keys", "telemetry", "operations", "operations-page"])
def test_each_read_sends_the_same_proven_bytes_on_both_clients(
    monkeypatch: pytest.MonkeyPatch, name: str, given: tuple[object, ...], target: str, answer: dict[str, object]
) -> None:
    sent: list[httpx.Request] = []
    read: list[object] = []
    for run in (by_blocking, by_awaiting):
        front = FakeFront(200, answer)
        counted(monkeypatch)
        read.append(run(front, name, given))
        (request,) = front.sent
        assert (request.method, request.url.raw_path.decode("ascii"), request.content) == ("GET", target, b"")
        sent.append(request)
    assert sorted(sent[0].headers.items()) == sorted(sent[1].headers.items())
    assert read[0] == read[1]


def test_a_products_keys_are_read_standing_or_ended_with_no_secret() -> None:
    assert by_blocking(FakeFront(200, KEYS_ANSWER), "keys_of", (PRODUCT,)) == KEYS


def test_the_fronts_telemetry_is_read_wall_by_wall() -> None:
    assert by_blocking(FakeFront(200, TELEMETRY_ANSWER), "telemetry", ()) == Telemetry(
        32, 7, (WallTelemetry(clients=(), clients_beyond=0, keys=(), refused_proofs=(), requests=(), routes=(), wall=SANDBOX),)
    )


def test_the_operations_of_a_window_are_read_and_the_last_page_has_no_next() -> None:
    codes = (CodeCount(acts=1, code="JG1213"),)
    environment = EnvironmentOperations(
        accepted=3, agents=(AgentOperations(accepted=3, agent=DEVELOPER, refused=1),), agents_beyond=0, codes=codes, environment="sandbox", product=PRODUCT, refused=1, unread=None, wall=SANDBOX
    )
    page = PlatformOperations(3, codes, (environment,), SINCE, NEXT, (ProductOperations(accepted=3, product=PRODUCT, refused=1),), 1, UNTIL, 4)
    assert by_blocking(FakeFront(200, OPERATIONS_ANSWER), "operations", (SINCE, UNTIL)) == page
    last = by_blocking(FakeFront(200, {**OPERATIONS_ANSWER, "next": ""}), "operations", (SINCE, UNTIL))
    assert isinstance(last, PlatformOperations) and last.next is None


@pytest.mark.parametrize("run", [by_blocking, by_awaiting])
@pytest.mark.parametrize(("name", "given", "target", "answer"), CASES[:3], ids=["keys", "telemetry", "operations"])
def test_the_fronts_refusal_is_raised_with_its_code(
    run: Callable[[FakeFront, str, tuple[object, ...]], object], name: str, given: tuple[object, ...], target: str, answer: dict[str, object]
) -> None:
    with pytest.raises(SregRefusal) as refused:
        run(FakeFront(409, {"code": "JG0900", "says": "the front refuses", "next": "ask again"}), name, given)
    assert (refused.value.code, refused.value.status) == ("JG0900", 409)
