"""The last three routes of contract 32 to get a sender, on both clients: the graph read, a wall founded alone and a product's key ended.

The graph read is held byte for byte as `tests.test_wall_calls` holds the other wall operations, its number (Graph is 36,
crates/contract/src/wire/asked/mod.rs) written here; the two portal orders as `tests.test_platform_reads` holds the platform's. The last
test holds every route of the contract to a sender.
"""

from __future__ import annotations

import json
from collections.abc import Callable
from pathlib import Path

import httpx
import pytest

from sysregister import routes
from sysregister.answers import CreationAnswer, ListedKey, UnitAt, UnitVersion, VersionFact
from sysregister.claim import Signer
from sysregister.creation import CreationInput, creation_body, creation_bytes
from sysregister.errors import SregRefusal, WireError
from sysregister.fact import TextValue
from sysregister.graph import AsOfRead, FromKind, FromNode, FromUnit, GraphAnswer, GraphNode, GraphUnit, InnerRead, MembersRead, NodesRead, UnitsPage, VersionsRead
from sysregister.ids import parse_id
from sysregister.key import OriginKey, Place
from sysregister.octets import from_base64, to_base64
from sysregister.routes import Route
from tests import test_platform_reads, test_wall_calls
from tests.support import Json
from tests.test_aio_routes import counted
from tests.test_developer import ENV_AGENT, ENV_WALL, proof_holds, proofs
from tests.test_platform import DEVELOPER, PRODUCT, PROJECT, SANDBOX_KEY
from tests.test_wall_calls import Called, WallFront, payload_of, refusing

SOURCES = Path(__file__).resolve().parents[1] / "src" / "sysregister"
UNIT = parse_id("01950000-0000-7000-8000-00000000b001")
NODE = parse_id("01950000-0000-7000-8000-00000000b002")
TITLE = parse_id("01950000-0000-7000-8000-00000000b003")
TRANSACTION = parse_id("01950000-0000-7000-8000-00000000b004")
AT = "2026-12-01T00:00:00Z"

FROM_UNIT: FromUnit = {
    "by": "unit",
    "unit": UNIT,
    "kind": "Item",
    "facts": [TITLE],
    "hops": [
        {
            "hop": "nodes",
            "kind": "Order",
            "limit": 10,
            "hops": [
                {"hop": "members", "kind": "Item", "limit": 50, "after": UNIT, "facts": [], "hops": []},
                {"hop": "inner", "kind": "Batch", "limit": 1, "hops": []},
            ],
        },
        {"hop": "versions", "limit": 5, "after": 2},
        {"hop": "asOf", "at": 1_700_000_000_000_000},
    ],
}
FROM_KIND: FromKind = {"by": "kind", "kind": "Item", "limit": 2, "facts": [], "hops": []}
FROM_NODE: FromNode = {"by": "node", "node": NODE, "kind": "Order", "hops": []}

FACT: dict[str, Json] = {"name": "title", "attribute": TITLE, "line": 1, "value_type": 4, "value": to_base64(b"Lamp"), "stance": 1}
FACT_READ = VersionFact("title", TITLE, 1, 4, TextValue("Lamp"), "assert")
MEMBER: dict[str, Json] = {"unit": UNIT, "kind": "Item", "kind_version": 3, "facts": [], "hops": []}
STOOD: dict[str, Json] = {"at": AT, "facts": [], "holdings": [], "stood": False, "transaction": None, "unit": UNIT, "version": None}
IN_ORDER: dict[str, Json] = {
    "node": NODE,
    "kind": "Order",
    "kind_version": 2,
    "hops": [{"hop": "members", "members": [MEMBER], "next": UNIT}, {"hop": "inner", "nodes": [], "next": None}],
}
UNIT_ANSWER: dict[str, Json] = {
    "root": {
        "by": "unit",
        "unit": {
            "unit": UNIT,
            "kind": "Item",
            "kind_version": 3,
            "facts": [FACT],
            "hops": [
                {"hop": "nodes", "nodes": [IN_ORDER], "next": None},
                {"hop": "versions", "versions": [{"version": 3, "transaction": TRANSACTION, "time": 9, "facts": [FACT]}], "next": 3},
                {"hop": "asOf", "stood": STOOD},
            ],
        },
    },
    "most_rows": 517,
}
UNIT_READ = GraphAnswer(
    GraphUnit(
        UNIT,
        "Item",
        3,
        (FACT_READ,),
        (
            NodesRead((GraphNode(NODE, "Order", 2, (MembersRead((GraphUnit(UNIT, "Item", 3, (), ()),), UNIT), InnerRead((), None))),), None),
            VersionsRead((UnitVersion(3, TRANSACTION, 9, (FACT_READ,)),), 3),
            AsOfRead(UnitAt(AT, (), (), False, None, UNIT, None)),
        ),
    ),
    517,
)
KIND_ANSWER: dict[str, Json] = {"root": {"by": "kind", "units": [], "next": UNIT}, "most_rows": 2}
NODE_ANSWER: dict[str, Json] = {"root": {"by": "node", "node": {"node": NODE, "kind": "Order", "kind_version": 2, "hops": []}}, "most_rows": 1}


def graph_called(query: FromUnit | FromKind | FromNode, answer: dict[str, Json]) -> Called:
    return Called("graph", (query,), routes.GRAPH, 36, "graph", answer, GraphAnswer, body=json.dumps(query, separators=(",", ":")))


GRAPHS = (
    (graph_called(FROM_UNIT, UNIT_ANSWER), UNIT_READ),
    (graph_called(FROM_KIND, KIND_ANSWER), GraphAnswer(UnitsPage((), UNIT), 2)),
    (graph_called(FROM_NODE, NODE_ANSWER), GraphAnswer(GraphNode(NODE, "Order", 2, ()), 1)),
)


@pytest.mark.parametrize(("called", "read"), GRAPHS, ids=["unit", "kind", "node"])
def test_a_graph_read_sends_its_tree_as_written_on_both_clients_and_reads_every_hop(monkeypatch: pytest.MonkeyPatch, called: Called, read: GraphAnswer) -> None:
    one, other = WallFront(200, called.answer), WallFront(200, called.answer)
    assert test_wall_calls.by_blocking(monkeypatch, one, called) == read
    assert test_wall_calls.by_awaiting(monkeypatch, other, called) == read
    assert other.sent == one.sent
    (sent,) = one.sent
    target = f"/v1/products/{PRODUCT}/walls/{ENV_WALL}/graph"
    assert (sent.method, sent.target, sent.content) == ("POST", target, called.body.encode("utf-8"))
    proof_holds(proofs(json.loads(dict(sent.headers)["jowgik-proof"])), ENV_WALL, payload_of(called, target), agent=ENV_AGENT)


@pytest.mark.parametrize(
    "answer",
    [
        {},
        {"root": {"by": "edge"}, "most_rows": 1},
        {"root": {"by": "kind", "units": []}, "most_rows": 1},
        {"root": {"by": "node", "node": {"node": NODE, "kind": "Order", "kind_version": 2, "hops": [{"hop": "nodes", "nodes": [], "next": None}]}}, "most_rows": 1},
    ],
    ids=["empty", "root", "cursor", "hop"],
)
def test_a_graph_answer_that_is_not_the_fronts_is_a_wire_error(monkeypatch: pytest.MonkeyPatch, answer: dict[str, Json]) -> None:
    with pytest.raises(WireError):
        test_wall_calls.by_blocking(monkeypatch, WallFront(200, answer), graph_called(FROM_NODE, answer))


def test_a_refused_graph_read_is_raised_with_its_code(monkeypatch: pytest.MonkeyPatch) -> None:
    with pytest.raises(SregRefusal) as refused:
        test_wall_calls.by_blocking(monkeypatch, refusing(), GRAPHS[0][0])
    assert (refused.value.code, refused.value.status) == ("JG0900", 409)


Running = Callable[[test_platform_reads.FakeFront, str, tuple[object, ...]], object]


def ordered(monkeypatch: pytest.MonkeyPatch, name: str, given: tuple[object, ...], answer: dict[str, object], read: object) -> httpx.Request:
    """The one request the order `name` sends, the same from both clients, its proof held by the fake front and its answer read as `read`."""
    sent: list[httpx.Request] = []
    runs: tuple[Running, ...] = (test_platform_reads.by_blocking, test_platform_reads.by_awaiting)
    for run in runs:
        front = test_platform_reads.FakeFront(200, answer)
        counted(monkeypatch)
        assert run(front, name, given) == read
        (request,) = front.sent
        sent.append(request)
    assert (sent[0].method, sent[0].url, sent[0].content) == (sent[1].method, sent[1].url, sent[1].content)
    assert sorted(sent[0].headers.items()) == sorted(sent[1].headers.items())
    return sent[0]


def test_a_wall_is_founded_alone_with_its_key_its_act_and_its_environment(monkeypatch: pytest.MonkeyPatch) -> None:
    key = OriginKey(bytes([9] * 32))
    place = Place(PROJECT, NODE, UNIT, TITLE)
    creation = CreationInput(place, Signer(key, place), TRANSACTION, TITLE, "founds the wall")
    body = creation_body(creation, "live")
    answer: dict[str, object] = {"outcome": "applied", "key": "the key's name", "transaction": TRANSACTION, "time": 5, "code": None, "first": True, "started": [TITLE], "next": None, "says": None, "suggestions": [], "units": [TITLE]}
    read = CreationAnswer("applied", "the key's name", TRANSACTION, 5, None, True, (TITLE,), None, None, None, None, None, None, (), (TITLE,))
    request = ordered(monkeypatch, "found_wall", (PROJECT, body), answer, read)
    assert (request.method, request.url.path) == ("POST", f"/v1/walls/{PROJECT}/founding")
    sent = json.loads(request.content)
    assert from_base64(sent["command"]) == creation_bytes(creation)
    assert sent["key"] == {"origin": NODE, "id": UNIT, "agent": TITLE, "public": to_base64(key.public_bytes)}
    assert sent["environment"] == "live"


def test_a_products_key_is_ended_on_its_developers_order(monkeypatch: pytest.MonkeyPatch) -> None:
    shown = test_platform_reads.KEYS_ANSWER["keys"]
    assert isinstance(shown, list)
    read = test_platform_reads.KEYS.keys[0]
    assert isinstance(read, ListedKey)
    request = ordered(monkeypatch, "end_key", (PRODUCT, SANDBOX_KEY, DEVELOPER), shown[0], read)
    assert (request.method, request.url.path) == ("POST", f"/v1/platform/products/{PRODUCT}/keys/{SANDBOX_KEY}/end")
    assert json.loads(request.content) == {"developer": DEVELOPER}


def test_every_route_of_the_contract_is_named_by_a_sender() -> None:
    held = {name: route for name, route in vars(routes).items() if isinstance(route, Route)}
    calls = "\n".join(path.read_text(encoding="utf-8") for path in SOURCES.glob("*.py") if path.name not in ("routes.py", "wire.py", "command.py", "creation.py"))
    unsent = [name for name in held if f"path_of({name}, " not in calls and f"_operation(OP_{name}, " not in calls]
    assert len(held) == 68
    assert unsent == []
