"""The calls of a wall's counts, history, exports, grants and dated reads (`SregCalls`, `LedgerCalls.statement`) on both clients.

Each call is made by the blocking client and by the async one against one fake front, with the claims' ids counted from the same start, so a
request that differs in one byte is seen. The method, the target and the body each call must send are written out here, and its proof is
held to the hash the front makes of them (`Asked::request` and `Asked::hash`, crates/contract/src/wire/asked), its number written here too.
"""

from __future__ import annotations

import asyncio
import json
from collections.abc import Callable
from dataclasses import dataclass

import httpx
import pytest

import sysregister
from sysregister import aio, answers, routes
from sysregister.developer import SregCalls
from sysregister.errors import SregRefusal, WireError
from sysregister.ids import parse_id
from sysregister.leaf import Domain, f_bytes, f_id, f_int, f_text, leaf
from sysregister.measures import measure_of
from sysregister.money import Ledger, LedgerCalls
from sysregister.routes import Route
from tests.support import Json
from tests.test_aio_routes import Sent, counted, refusal_in, route_of
from tests.test_developer import ENV_AGENT, ENV_WALL, SECRET_TEXT, WALL, place_answer, proof_holds, proofs
from tests.test_platform import PRODUCT

UNIT = parse_id("01950000-0000-7000-8000-00000000a001")
AGENT = parse_id("01950000-0000-7000-8000-00000000a002")
ENDPOINT = parse_id("01950000-0000-7000-8000-00000000a003")
NODE = parse_id("01950000-0000-7000-8000-00000000a004")
WON = measure_of(WALL, "KRW")

SINCE, UNTIL = "2026-12-01T00:00:00Z", "2026-12-31T23:59:59Z"
SINCE_SENT, UNTIL_SENT = "2026-12-01T00%3A00%3A00Z", "2026-12-31T23%3A59%3A59Z"

METER: dict[str, Json] = {"measuredAt": SINCE, "source": "the wall", "status": "measured", "unit": "count", "value": 3}
METERS = (
    "acts",
    "awakeSeconds",
    "clientErrors",
    "cpuSeconds",
    "databaseBytes",
    "egressBytes",
    "headStoreBytes",
    "inboundBytes",
    "monthlyActiveUsers",
    "pausedSeconds",
    "reads",
    "requests",
    "serverErrors",
    "writes",
)
PAUSED: dict[str, Json] = {"measuredAt": SINCE, "source": "the wall", "status": "measured", "unit": "time", "value": None}
USAGE_ANSWER: dict[str, Json] = {
    **{name: METER for name in METERS},
    "days": [],
    "lastPauseAt": PAUSED,
    "lastWakeAt": PAUSED,
    "period": {"start": SINCE, "end": UNTIL},
}
STOOD: dict[str, Json] = {"unit": UNIT, "facts": [], "holdings": [{"measure": WON, "net": 5}], "stood": True, "transaction": NODE, "version": 2}


@dataclass(frozen=True)
class Called:
    """One call, the request it must send and the answer the front gives it."""

    name: str
    given: tuple[object, ...]
    route: Route
    number: int
    """The number of what the call asks (`Asked::number`)."""
    rest: str
    """The target after the wall's path."""
    answer: dict[str, Json]
    read: type[object]
    body: str = ""
    of_ledger: bool = False


CALLS = (
    Called("usage", (), routes.USAGE, 15, "usage", USAGE_ANSWER, answers.Usage),
    Called("unit_counts", (), routes.UNIT_COUNTS, 22, "units/count", {"kinds": [{"kind": "Note", "units": 2}], "total": 2}, answers.UnitCounts),
    Called("unit_counts", ("Note & Co",), routes.UNIT_COUNTS, 22, "units/count?kind=Note%20%26%20Co", {"kinds": [], "total": 0}, answers.UnitCounts),
    Called(
        "act_counts",
        (SINCE, UNTIL),
        routes.ACT_COUNTS,
        16,
        f"acts/count?from={SINCE_SENT}&to={UNTIL_SENT}",
        {"accepted": 4, "refused": 1, "codes": [{"code": "JG1213", "acts": 1}], "from": SINCE, "to": UNTIL},
        answers.ActCounts,
    ),
    Called("deploys", (), routes.DEPLOYS, 16, "deploys", {"wall": ENV_WALL, "deploys": []}, answers.DeployList),
    Called("telemetry", (), routes.TELEMETRY, 21, "telemetry", {"contract": 32, "since": 1, "walls": []}, answers.Telemetry),
    Called(
        "enable_webhook",
        (ENDPOINT,),
        routes.ENABLE_WEBHOOK,
        17,
        f"webhooks/{ENDPOINT}/enable",
        {"id": ENDPOINT, "url": "https://example.com/hook", "signingKeyId": NODE, "deliveries": []},
        answers.Webhook,
        body="{}",
    ),
    Called("export_dump", (7, 1), routes.EXPORT_DUMP, 19, "exports/7?format=1", {"format": 1, "statements": ["select 1"], "through": 7, "wall": ENV_WALL}, answers.ExportDump),
    Called("export_dump", (7, 2), routes.EXPORT_DUMP, 19, "exports/7?format=2", {"format": 2, "statements": [], "through": 7, "wall": ENV_WALL}, answers.ExportDump),
    Called("agent_keys", (AGENT,), routes.AGENT_KEYS, 34, f"agents/{AGENT}/keys", {"agent": AGENT, "keys": [], "grants": []}, answers.AgentKeyList),
    Called("held_grants", (), routes.GRANTS, 25, "grants", {"wall": ENV_WALL, "grants": [], "next": ""}, answers.GrantList),
    Called("held_grants", (20, NODE), routes.GRANTS, 25, f"grants?limit=20&after={NODE}", {"wall": ENV_WALL, "grants": [], "next": ""}, answers.GrantList),
    Called("unit_nodes", (UNIT,), routes.UNIT_NODES, 24, f"units/{UNIT}/nodes", {"unit": UNIT, "nodes": [], "next": ""}, answers.UnitNodes),
    Called("unit_nodes", (UNIT, 1, NODE), routes.UNIT_NODES, 24, f"units/{UNIT}/nodes?limit=1&after={NODE}", {"unit": UNIT, "nodes": [], "next": NODE}, answers.UnitNodes),
    Called(
        "kind_versions",
        ("Note & Co", 5, "3"),
        routes.KIND_VERSIONS,
        26,
        "kinds/Note%20%26%20Co/versions?limit=5&after=3",
        {"wall": ENV_WALL, "kind": "Note & Co", "versions": [], "dependents": ["Deal"], "next": ""},
        answers.KindVersions,
    ),
    Called("as_of", (UNIT, SINCE), routes.AS_OF, 28, f"units/{UNIT}/as-of?at={SINCE_SENT}", {**STOOD, "at": SINCE}, answers.UnitAt),
    Called("dated", (UNIT, SINCE), routes.DATED, 29, f"units/{UNIT}/dated?date={SINCE_SENT}", {**STOOD, "date": SINCE, "businessDate": 1}, answers.UnitDated),
    Called(
        "statement",
        (UNIT, "KRW", SINCE, UNTIL),
        routes.STATEMENT,
        27,
        f"units/{UNIT}/statement?measure={WON}&from={SINCE_SENT}&to={UNTIL_SENT}",
        {"from": SINCE, "to": UNTIL, "unit": UNIT, "measure": WON, "lines": [{"amount": -5, "balance": 5, "line": 1, "time": 9, "transaction": NODE}]},
        answers.Statement,
        of_ledger=True,
    ),
)

every_call = pytest.mark.parametrize("called", CALLS, ids=lambda called: f"{called.name}-{called.rest}")


class WallFront:
    """A fake front that answers the key's place, under a product or under none, and every other request with one reply."""

    def __init__(self, status: int, answer: dict[str, Json], product: bool = True) -> None:
        self.status = status
        self.answer = answer
        self.product = product
        self.sent: list[Sent] = []

    def __call__(self, request: httpx.Request) -> httpx.Response:
        if request.url.path.endswith("/place"):
            return httpx.Response(200, json={**place_answer(), "product": PRODUCT} if self.product else place_answer())
        self.sent.append(Sent(request.method, request.url.raw_path.decode("ascii"), tuple(sorted(request.headers.items())), request.content))
        return httpx.Response(self.status, json=self.answer)


def refusing() -> WallFront:
    return WallFront(409, {"code": "JG0900", "says": "the front refuses", "next": "ask again"})


def by_blocking(monkeypatch: pytest.MonkeyPatch, front: WallFront, called: Called) -> object:
    db = sysregister.sreg("http://front.test", SECRET_TEXT, client=httpx.Client(transport=httpx.MockTransport(front)))
    db.place()
    counted(monkeypatch)
    answer: object = getattr(Ledger(db) if called.of_ledger else db, called.name)(*called.given)
    return answer


def by_awaiting(monkeypatch: pytest.MonkeyPatch, front: WallFront, called: Called) -> object:
    async def run() -> object:
        async with httpx.AsyncClient(transport=httpx.MockTransport(front)) as client:
            db = aio.sreg("http://front.test", SECRET_TEXT, client=client)
            await db.place()
            counted(monkeypatch)
            answer: object = await getattr(LedgerCalls(db) if called.of_ledger else db, called.name)(*called.given)
            return answer

    return asyncio.run(run())


Calling = Callable[[pytest.MonkeyPatch, WallFront, Called], object]


def payload_of(called: Called, target: str) -> bytes:
    """The hash the front holds the call's proof to: the wall alone for the usage meters, the whole request for every other."""
    asked = [f_text("jowgik.front.read.1"), f_int(called.number), f_id(ENV_WALL)]
    if called.route == routes.USAGE:
        return leaf(Domain.COMMAND, asked)
    return leaf(Domain.COMMAND, [*asked, f_text(called.route.method), f_text(target), f_bytes(called.body.encode("utf-8"))])


@every_call
def test_a_call_sends_the_same_bytes_on_both_clients_and_they_are_the_routes(monkeypatch: pytest.MonkeyPatch, called: Called) -> None:
    one, other = WallFront(200, called.answer), WallFront(200, called.answer)
    by_blocking(monkeypatch, one, called)
    by_awaiting(monkeypatch, other, called)
    assert other.sent == one.sent
    (sent,) = one.sent
    target = f"/v1/products/{PRODUCT}/walls/{ENV_WALL}/{called.rest}"
    assert (sent.method, sent.target, sent.content) == (called.route.method, target, called.body.encode("utf-8"))
    assert route_of(sent) == called.route
    headers = dict(sent.headers)
    assert headers["x-sreg-product"] == PRODUCT
    proof_holds(proofs(json.loads(headers["jowgik-proof"])), ENV_WALL, payload_of(called, target), agent=ENV_AGENT)


@every_call
def test_a_wall_placed_under_no_product_is_asked_by_its_own_path(monkeypatch: pytest.MonkeyPatch, called: Called) -> None:
    one, other = WallFront(200, called.answer, product=False), WallFront(200, called.answer, product=False)
    by_blocking(monkeypatch, one, called)
    by_awaiting(monkeypatch, other, called)
    assert other.sent == one.sent
    target = f"/v1/walls/{ENV_WALL}/{called.rest}"
    assert [each.target for each in one.sent] == [target]
    proof_holds(proofs(json.loads(dict(one.sent[0].headers)["jowgik-proof"])), ENV_WALL, payload_of(called, target), agent=ENV_AGENT)


@every_call
def test_a_call_reads_the_routes_answer_as_its_generated_type_on_both_clients(monkeypatch: pytest.MonkeyPatch, called: Called) -> None:
    one = by_blocking(monkeypatch, WallFront(200, called.answer), called)
    assert type(one) is called.read
    assert by_awaiting(monkeypatch, WallFront(200, called.answer), called) == one


@every_call
@pytest.mark.parametrize("calling", [by_blocking, by_awaiting])
def test_an_answer_that_is_not_the_contracts_is_refused(monkeypatch: pytest.MonkeyPatch, calling: Calling, called: Called) -> None:
    with pytest.raises(WireError):
        calling(monkeypatch, WallFront(200, {}), called)


@every_call
def test_a_refusal_is_the_same_on_both_clients(monkeypatch: pytest.MonkeyPatch, called: Called) -> None:
    with pytest.raises(SregRefusal) as one:
        by_blocking(monkeypatch, refusing(), called)
    with pytest.raises(SregRefusal) as other:
        by_awaiting(monkeypatch, refusing(), called)
    assert refusal_in(other.value) == refusal_in(one.value)
    assert (one.value.code, one.value.status) == ("JG0900", 409)


def test_the_words_of_each_call_are_on_the_blocking_client_too() -> None:
    for called in CALLS:
        if not called.of_ledger:
            assert getattr(sysregister.Sreg, called.name).__doc__ == getattr(SregCalls, called.name).__doc__ is not None
