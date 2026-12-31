"""The platform's orders on both clients: an invited developer's start, a product's rename, stop and restore, a member's removal, and the
administration's stop, restore, delete and rollback. Each request is held byte for byte with the portal's proof
(`tests.test_platform.checked`), its body against the fields docs/contract.json names, and its answer against the contract's own type."""

from __future__ import annotations

import json
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

import httpx
import pytest

from sysregister import routes
from sysregister.answers import DeveloperInvited, MemberRemoved, ProductDeleted, ProductRenamed, ProductRestored, ProductRolledBack, ProductStopped
from sysregister.errors import SregRefusal
from sysregister.ids import parse_id
from sysregister.routes import Route
from tests.test_aio_routes import counted
from tests.test_platform import DEVELOPER, ORGANIZATION, PRODUCT, SANDBOX_KEY, SANDBOX_SECRET, keys_answer
from tests.test_platform_reads import FakeFront, by_awaiting, by_blocking

CONTRACT = json.loads((Path(__file__).resolve().parents[3] / "docs" / "contract.json").read_text(encoding="utf-8"))
MEMBER = parse_id("01950000-0000-7000-8000-0000000000bb")
ADMIN = parse_id("01950000-0000-7000-8000-0000000000cc")
MEMBERSHIP = parse_id("01950000-0000-7000-8000-0000000000dd")
UNDER = f"/v1/platform/products/{PRODUCT}"

STOPPED: dict[str, object] = {"product": PRODUCT, "state": "stopped"}
RESTORED: dict[str, object] = {"product": PRODUCT, "state": "active", "keys": [keys_answer()["sandbox"]]}
CLOSED: dict[str, object] = {"product": PRODUCT, "state": "closed"}
INVITED: dict[str, object] = {"developer": DEVELOPER, "organization": ORGANIZATION, "membership": MEMBERSHIP}


@dataclass(frozen=True)
class Order:
    """One call, the route it is sent to, the exact target and body it sends, and the front's answer with the type it is read as."""

    name: str
    given: tuple[object, ...]
    route: Route
    target: str
    body: str
    answer: dict[str, object]
    read: type[object]


ORDERS: tuple[Order, ...] = (
    Order(
        "start_invited_developer",
        (ORGANIZATION, "dev@example.test"),
        routes.INVITED_DEVELOPER,
        f"/v1/platform/organizations/{ORGANIZATION}/developers",
        '{"account": "dev@example.test"}',
        INVITED,
        DeveloperInvited,
    ),
    Order(
        "start_invited_developer",
        (ORGANIZATION, "dev@example.test", DEVELOPER),
        routes.INVITED_DEVELOPER,
        f"/v1/platform/organizations/{ORGANIZATION}/developers",
        f'{{"account": "dev@example.test", "developer": "{DEVELOPER}"}}',
        INVITED,
        DeveloperInvited,
    ),
    Order(
        "rename_product",
        (PRODUCT, DEVELOPER, "Shop two"),
        routes.PRODUCT_RENAME,
        f"{UNDER}/rename",
        f'{{"developer": "{DEVELOPER}", "name": "Shop two"}}',
        {"product": PRODUCT, "name": "Shop two"},
        ProductRenamed,
    ),
    Order("stop_product", (PRODUCT, DEVELOPER), routes.PRODUCT_STOP, f"{UNDER}/stop", f'{{"developer": "{DEVELOPER}"}}', STOPPED, ProductStopped),
    Order("restore_product", (PRODUCT, DEVELOPER), routes.PRODUCT_RESTORE, f"{UNDER}/restore", f'{{"developer": "{DEVELOPER}"}}', RESTORED, ProductRestored),
    Order(
        "remove_member",
        (PRODUCT, MEMBER, DEVELOPER),
        routes.PRODUCT_MEMBER_REMOVE,
        f"{UNDER}/members/{MEMBER}/remove",
        f'{{"developer": "{DEVELOPER}"}}',
        {"product": PRODUCT, "developer": MEMBER, "state": "removed"},
        MemberRemoved,
    ),
    Order(
        "admin_stop_product",
        (PRODUCT, ADMIN, "a policy violation"),
        routes.PRODUCT_ADMIN_STOP,
        f"{UNDER}/admin/stop",
        f'{{"admin": "{ADMIN}", "reason": "a policy violation"}}',
        STOPPED,
        ProductStopped,
    ),
    Order(
        "admin_restore_product",
        (PRODUCT, ADMIN, "an admin's order"),
        routes.PRODUCT_ADMIN_RESTORE,
        f"{UNDER}/admin/restore",
        f'{{"admin": "{ADMIN}", "reason": "an admin\'s order"}}',
        RESTORED,
        ProductRestored,
    ),
    Order(
        "admin_delete_product",
        (PRODUCT, ADMIN, "a policy violation"),
        routes.PRODUCT_ADMIN_DELETE,
        f"{UNDER}/admin/delete",
        f'{{"admin": "{ADMIN}", "reason": "a policy violation"}}',
        CLOSED,
        ProductDeleted,
    ),
    Order(
        "admin_rollback_product",
        (PRODUCT, ADMIN, "an admin's order"),
        routes.PRODUCT_ADMIN_ROLLBACK,
        f"{UNDER}/admin/rollback",
        f'{{"admin": "{ADMIN}", "reason": "an admin\'s order"}}',
        {"product": PRODUCT, "moved": 2},
        ProductRolledBack,
    ),
)

each_order = pytest.mark.parametrize("order", ORDERS, ids=lambda order: f"{order.name}-{len(order.given)}")


@each_order
def test_each_order_sends_the_same_proven_bytes_on_both_clients_and_reads_the_contracts_answer(monkeypatch: pytest.MonkeyPatch, order: Order) -> None:
    sent: list[httpx.Request] = []
    for run in (by_blocking, by_awaiting):
        front = FakeFront(200, order.answer)
        counted(monkeypatch)
        assert type(run(front, order.name, order.given)) is order.read
        (request,) = front.sent
        assert (request.method, request.url.raw_path.decode("ascii"), request.content) == (order.route.method, order.target, order.body.encode("utf-8"))
        sent.append(request)
    assert sorted(sent[0].headers.items()) == sorted(sent[1].headers.items())


@each_order
def test_each_orders_body_holds_every_field_the_contract_requires_and_none_it_does_not_name(order: Order) -> None:
    [fields] = [each["body"] for each in CONTRACT["routes"] if (each["method"], each["path"]) == (order.route.method, order.route.path)]
    front = FakeFront(200, order.answer)
    by_blocking(front, order.name, order.given)
    sent = set(json.loads(front.sent[0].content))
    required = {name for name, schema in fields.items() if "optional" not in schema}
    assert required <= sent <= set(fields)


def test_every_optional_field_of_an_orders_body_is_sent_by_some_call() -> None:
    for route in {order.route for order in ORDERS}:
        [fields] = [each["body"] for each in CONTRACT["routes"] if (each["method"], each["path"]) == (route.method, route.path)]
        sent = {name for order in ORDERS if order.route == route for name in json.loads(order.body)}
        assert sent == set(fields), route.path


@pytest.mark.parametrize("run", [by_blocking, by_awaiting])
def test_the_answers_are_read_field_by_field(run: Callable[[FakeFront, str, tuple[object, ...]], object]) -> None:
    read = [run(FakeFront(200, order.answer), order.name, order.given) for order in ORDERS]
    restored = [each for each in read if isinstance(each, ProductRestored)]
    assert [each for each in read if not isinstance(each, ProductRestored)] == [
        DeveloperInvited(DEVELOPER, ORGANIZATION, MEMBERSHIP),
        DeveloperInvited(DEVELOPER, ORGANIZATION, MEMBERSHIP),
        ProductRenamed(PRODUCT, "Shop two"),
        ProductStopped(PRODUCT, "stopped"),
        MemberRemoved(PRODUCT, MEMBER, "removed"),
        ProductStopped(PRODUCT, "stopped"),
        ProductDeleted(PRODUCT, "closed"),
        ProductRolledBack(PRODUCT, 2),
    ]
    assert len(restored) == 2
    for each in restored:
        (key,) = each.keys
        assert (each.product, each.state, key.key, key.environment) == (PRODUCT, "active", SANDBOX_KEY, "sandbox")
        assert SANDBOX_SECRET not in repr(each)


@pytest.mark.parametrize("run", [by_blocking, by_awaiting])
@each_order
def test_the_fronts_refusal_of_an_order_is_raised_with_its_code(run: Callable[[FakeFront, str, tuple[object, ...]], object], order: Order) -> None:
    with pytest.raises(SregRefusal) as refused:
        run(FakeFront(409, {"code": "JG1576", "says": "the front refuses", "next": "ask the owner"}), order.name, order.given)
    assert (refused.value.code, refused.value.status) == ("JG1576", 409)
