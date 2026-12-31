"""The act builders and the version check against a running front (scripts/test.sh): several units started in one act, several changes in one act,
a change that read a version the unit has moved past is refused JG1390 and writes nothing, and a fact is taken back by naming its value."""

from __future__ import annotations

import pytest

import sysregister
from sysregister.developer import Done
from sysregister.errors import SregRefusal
from sysregister.named import StatedFact, UnstatedFact

from .env import Product, front_url, made_product, pause

NOTE = (
    '{"kinds":[{"name":"Note","atom":"entity","access":"open","state":"status","first":"draft","steps":[{"from":"draft","to":"published"}],'
    '"facts":[{"name":"status","sensitive":false,"required":true,"limits":{"type":"text","shortest":1,"longest":9,"format":["letter"],'
    '"choices":{"only":["draft","published"]}}},{"name":"price","sensitive":false,"required":false,"limits":{"type":"amount","least":0,"most":100000000}}]}]}'
)


@pytest.fixture(scope="module")
def db() -> sysregister.Sreg:
    product: Product = made_product("live-acts@example.test")
    client = sysregister.sreg(front_url(), product.keys.sandbox.secret, definitions=NOTE)
    assert isinstance(client.deploy(NOTE, "sandbox", "the first release"), Done)
    return client


def test_two_notes_started_in_one_act_are_two_units_of_one_transaction(db: sysregister.Sreg) -> None:
    pause()
    started = db.acts().starting().add("Note", {"status": "draft", "price": sysregister.amount(10)}).add("Note", {"status": "draft"}).send()
    assert len(started.units) == 2 and started.units[0] != started.units[1]
    pause()
    listed = db.kind("Note").list()
    assert {each.unit for each in listed if each.transaction == started.transaction} == set(started.units)


def test_two_changes_in_one_act_are_both_applied_and_a_stale_expected_version_writes_none_of_them(db: sysregister.Sreg) -> None:
    pause()
    first, second = db.acts().starting().add("Note", {"status": "draft"}).add("Note", {"status": "draft"}).send().units
    pause()
    version = db.kind("Note").version_of(first)
    pause()
    db.acts().changing().add(first, {"status": "published"}, expect=version).add(second, {"status": "published"}).send()
    pause()
    assert isinstance(db.kind("Note").get(second, ["status"]).facts[0], StatedFact)
    pause()
    with pytest.raises(SregRefusal) as moved:
        db.acts().changing().add(first, {"price": sysregister.amount(1)}, expect=version).add(second, {"price": sysregister.amount(2)}).send()
    assert moved.value.code == "JG1390"
    pause()
    assert isinstance(db.kind("Note").get(second, ["price"]).facts[0], UnstatedFact)


def test_a_fact_is_taken_back_by_naming_its_value(db: sysregister.Sreg) -> None:
    pause()
    unit = db.kind("Note").start({"status": "draft", "price": sysregister.amount(500)}).unit
    pause()
    assert isinstance(db.kind("Note").get(unit, ["price"]).facts[0], StatedFact)
    pause()
    db.acts().retracting().add(unit, {"price": sysregister.amount(500)}).send()
    pause()
    assert isinstance(db.kind("Note").get(unit, ["price"]).facts[0], UnstatedFact)
