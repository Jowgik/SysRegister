"""The async client of a developer's environment, its platform and its ledger, against the fake fronts the blocking client's tests check
every proof with, and what is the async client's own: its calls run together, its waits give the event loop back, its place is read once."""

from __future__ import annotations

import asyncio
from collections.abc import Callable, Coroutine

import httpx
import pytest

from sysregister import aio
from sysregister._transport import AwaitingTransport, BlockingTransport, CallSuspended, driven
from sysregister.command import Operation
from sysregister.developer import DeployProgress, DeployTimedOut, Done, Refused
from sysregister.errors import EngineRefused, SregRefusal, SregTransportError, WireError
from sysregister.ids import issue_id
from sysregister.key import OriginKey
from sysregister.moves import Move
from sysregister.node_id import begun_node_id
from sysregister.platform import MemberJoined, MemberRefusedAfterWaiting
from tests import test_acts, test_money, test_nodes, test_platform
from tests.test_aio_routes import portal_key
from tests.test_developer import DEFINITIONS, ENV_WALL, SECRET_TEXT, DeployFront, Front, deploy_answer, place_answer

Answering = Callable[[httpx.Request], httpx.Response]


def connect(front: Answering, definitions: str | None = None, secret: str = SECRET_TEXT) -> aio.AsyncSreg:
    return aio.sreg("http://front.test", secret, definitions, httpx.AsyncClient(transport=httpx.MockTransport(front)))


def test_a_unit_is_started_changed_listed_and_read_by_the_names_of_its_facts() -> None:
    front = Front()

    async def run() -> None:
        db = connect(front, DEFINITIONS)
        note = await db.kind("Note").start({"status": "draft"})
        assert note.unit == front.units[0]["unit"] and note.first is True
        await db.kind("Note").change(note.unit, {"status": "published"})
        listed = await db.kind("Note").list(["status"])
        assert [each.unit for each in listed] == [note.unit]
        read = await db.kind("Note").get(note.unit)
        assert [each.name for each in read.facts] == ["status", "price"]
        assert await db.kind("Note").version_of(note.unit) == 1
        await db.close()

    asyncio.run(run())
    assert len(front.applied_text) == 2


def test_calls_that_start_together_read_the_keys_place_once() -> None:
    front = Front()

    async def run() -> None:
        db = connect(front)
        await asyncio.gather(*(db.kind("Note").list() for _ in range(5)))

    asyncio.run(run())
    asked = [each.url.path.endswith("/place") for each in front.seen]
    assert asked.count(True) == 1 and asked.count(False) == 5


def test_two_calls_are_in_flight_together() -> None:
    """The first request is answered only once the second has arrived, so calls sent one after the other would never end."""

    async def run() -> None:
        second_arrived = asyncio.Event()
        arrived: list[str] = []

        async def front(request: httpx.Request) -> httpx.Response:
            arrived.append(request.url.path)
            if len(arrived) == 1:
                await second_arrived.wait()
            else:
                second_arrived.set()
            return httpx.Response(200, json={"version": 33})

        client = aio.AsyncFront("http://front.test", httpx.AsyncClient(transport=httpx.MockTransport(front)))
        one, other = await asyncio.gather(client.checked_contract_version(), client.checked_contract_version())
        assert (one, other) == (33, 33)

    asyncio.run(run())


def test_the_async_wait_gives_the_loop_back_and_the_blocking_client_refuses_a_call_that_suspends() -> None:
    awaiting = AwaitingTransport(httpx.AsyncClient())
    with pytest.raises(CallSuspended):
        driven(awaiting.wait(0))
    driven(BlockingTransport(httpx.Client()).wait(0))


def test_a_deploy_waits_for_the_sealer_and_ends_as_the_blocking_one_does() -> None:
    told: list[DeployProgress] = []
    sealed = DeployFront([(200, deploy_answer(sealing=["Note"])), (200, deploy_answer(done=True))])
    done = asyncio.run(connect(sealed).deploy(DEFINITIONS, "sandbox", "the first release", interval=0.001, timeout=0.05, on_progress=told.append))
    assert isinstance(done, Done) and done.calls == 2 and told == [DeployProgress(("Note",))]
    never = DeployFront([(200, deploy_answer(sealing=["Note"])) for _ in range(50)])
    late = asyncio.run(connect(never).deploy(DEFINITIONS, "sandbox", "the first release", interval=0.001, timeout=0.005))
    assert isinstance(late, DeployTimedOut) and late.calls == 5
    refusal = {"wall": ENV_WALL, "code": "JG0900", "transaction": issue_id(), "units": []}
    refused = asyncio.run(connect(DeployFront([(409, deploy_answer(refused=refusal))])).deploy(DEFINITIONS, "sandbox", "the first release"))
    assert isinstance(refused, Refused) and refused.refusal.code == "JG0900"


def test_a_deploy_keeps_the_definitions_it_compiled() -> None:
    async def run() -> None:
        db = connect(DeployFront([(200, deploy_answer(done=True))]))
        assert db.definitions() is None
        await db.deploy(DEFINITIONS, "sandbox", "the first release")
        assert db.definitions() is not None

    asyncio.run(run())


def failing(call: Callable[[aio.AsyncFront], Coroutine[object, object, object]], front: Answering, cold_start_ms: float | None = None) -> None:
    asyncio.run(run_with(call, front, cold_start_ms))


async def run_with(call: Callable[[aio.AsyncFront], Coroutine[object, object, object]], front: Answering, cold_start_ms: float | None) -> object:
    async with httpx.AsyncClient(transport=httpx.MockTransport(front)) as client:
        return await call(aio.AsyncFront("http://front.test", client, cold_start_ms))


def test_an_act_the_engine_refused_carries_its_code_its_http_status_and_its_transaction() -> None:
    transaction = issue_id()
    answer = {"outcome": "refused", "code": "JG1259", "says": "it breaks", "next": "change it", "transaction": transaction, "time": 9, "units": [], "suggestions": [], "first": True}
    with pytest.raises(SregRefusal) as raised:
        failing(lambda front: front.checked_contract_version(), lambda _request: httpx.Response(409, json=answer))
    assert (raised.value.code, raised.value.status, raised.value.came) == ("JG1259", 409, EngineRefused(transaction, 9))


def test_a_failed_connection_a_gateways_page_and_an_answer_outside_the_contract_are_the_typed_errors() -> None:
    def refuses(request: httpx.Request) -> httpx.Response:
        raise httpx.ConnectError("no route", request=request)

    with pytest.raises(SregTransportError) as unreached:
        failing(lambda front: front.checked_contract_version(), refuses)
    assert unreached.value.status is None and isinstance(unreached.value.failure, httpx.ConnectError)
    with pytest.raises(SregTransportError) as gateway:
        failing(lambda front: front.checked_contract_version(), lambda _request: httpx.Response(502, text="<html>bad gateway</html>"))
    assert gateway.value.status == 502
    with pytest.raises(WireError):
        failing(lambda front: front.checked_contract_version(), lambda _request: httpx.Response(200, json={}))


def test_a_waking_product_is_asked_again_and_one_that_never_wakes_is_a_transport_error() -> None:
    answers = iter([httpx.Response(503, headers={"retry-after": "0.001"}), httpx.Response(200, json={"version": 33})])
    assert asyncio.run(run_with(lambda front: front.checked_contract_version(), lambda _request: next(answers), None)) == 33
    with pytest.raises(SregTransportError) as asleep:
        failing(lambda front: front.checked_contract_version(), lambda _request: httpx.Response(503, headers={"retry-after": "0.001"}), 0)
    assert asleep.value.status == 503


def test_a_node_is_begun_joined_left_and_read() -> None:
    front = test_nodes.NodeFront(members=[(test_nodes.SALE, True), (test_nodes.VEHICLE, False)], units={"Sale": [test_nodes.SALE]})

    async def run() -> None:
        deals = connect(front, test_nodes.DEFINITIONS).node_kind("Deal")
        begun = await deals.begin(test_nodes.SALE, [test_nodes.VEHICLE])
        assert begun.node == begun_node_id(ENV_WALL, begun.transaction, 0)
        await deals.join(test_nodes.NODE, test_nodes.BUYER)
        await deals.leave(test_nodes.NODE, test_nodes.BUYER)
        assert await deals.members(test_nodes.NODE) == (test_nodes.SALE,)
        assert await deals.members_by_kind(test_nodes.NODE) == {"Sale": (test_nodes.SALE,), "Vehicle": (), "Buyer": ()}

    asyncio.run(run())
    assert len(front.acts) == 3


def test_an_act_of_several_parts_is_one_act() -> None:
    front = test_acts.ActFront()

    async def run() -> None:
        db = connect(front)
        started = await db.acts().starting().add("Note", {"status": "draft"}).add("Note", {"status": "draft"}).send()
        assert len(started.units) == 2
        first, second = started.units
        await db.acts().changing().add(first, {"status": "published"}).add(second, {"status": "published"}).send()

    asyncio.run(run())
    assert len(front.acts) == 2


def test_a_grant_and_an_agent_are_signed_commands_sent_in_order() -> None:
    acted: list[httpx.Request] = []

    def front(request: httpx.Request) -> httpx.Response:
        if request.url.path.endswith("/place"):
            return httpx.Response(200, json=place_answer())
        acted.append(request)
        return httpx.Response(200, json={"outcome": "applied", "transaction": issue_id(), "time": len(acted), "units": [], "started": []})

    async def run() -> None:
        db = connect(front)
        granted = await db.grants().create(Operation.STATE, [issue_id()])
        await db.grants().revoke(issue_id(), granted.node)
        agent = await db.agents().start()
        assert agent.unit == agent.key.agent and (agent.time, agent.key_time) == (3, 4)
        rotated = await db.agents().rotate(agent.unit, agent.key.id)
        assert (rotated.time, rotated.ended_time) == (5, 6)

    asyncio.run(run())
    assert len(acted) == 6


def test_the_ledger_moves_value_in_one_command_and_reads_a_balance_by_currency() -> None:
    front = test_money.Front()
    source, alice = issue_id(), issue_id()

    async def run() -> None:
        bank = aio.ledger("http://front.test", test_money.SECRET_TEXT, client=httpx.AsyncClient(transport=httpx.MockTransport(front)))
        await bank.transfer([Move("KRW", 1000, source, alice)])
        assert await bank.balance(alice, "KRW") is None
        await bank.close()

    asyncio.run(run())
    assert len(front.acted) == 1


def test_a_member_joins_once_the_front_answers_and_the_last_refusal_ends_a_wait_that_runs_out() -> None:
    async def run(front: test_platform.Front, timeout: float) -> object:
        portal = await aio.platform("http://front.test", portal_key(), httpx.AsyncClient(transport=httpx.MockTransport(front)))
        return await portal.add_member_when_sealed(test_platform.PRODUCT, test_platform.DEVELOPER, test_platform.SANDBOX, interval=0.001, timeout=timeout)

    joined = asyncio.run(run(test_platform.Front(refuse_members=2), 0.01))
    assert isinstance(joined, MemberJoined) and joined.calls == 3
    refused = asyncio.run(run(test_platform.Front(refuse_members=100), 0.004))
    assert isinstance(refused, MemberRefusedAfterWaiting) and refused.calls == 4 and refused.refusal.code == "JG1530"


def test_an_app_user_signs_in_with_a_device_key() -> None:
    wall, agent, origin, key = (issue_id() for _ in range(4))
    device = OriginKey.generate()

    def front(request: httpx.Request) -> httpx.Response:
        if request.url.path.endswith("/place"):
            return httpx.Response(200, json=place_answer())
        assert request.headers["origin"] == "https://app.example"
        return httpx.Response(200, json={"wall": wall, "agent": agent, "origin": origin, "key": key})

    signed = asyncio.run(connect(front).sign_in("pub-1", "id-token-1", "https://app.example", device))
    assert (signed.wall, signed.agent, signed.origin, signed.key) == (wall, agent, origin, key)
    assert signed.device_key is device
