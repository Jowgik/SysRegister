"""The end of a kind against a real front (design.md 4.7): the engine takes each step the SDK signs, a kind left out of the file is deprecated,
its end is moved both ways, a file that holds it again puts it back, and each refusal reaches the developer with its code and its words."""

from __future__ import annotations

import json
import time
from datetime import datetime, timedelta, timezone

import pytest

import sysregister
from sysregister import Code, end_date
from sysregister.developer import DeployOutcome, Done, Refused

from .env import SALE, front_url, made_product, pause

[SALE_KIND] = json.loads(SALE)["kinds"]
BOTH = json.dumps({"kinds": [SALE_KIND, {**SALE_KIND, "name": "Memo"}]})


@pytest.fixture(scope="module")
def db() -> sysregister.Sreg:
    product = made_product("live-kind-end@example.test")
    client = sysregister.sreg(front_url(), product.keys.sandbox.secret)
    assert deployed(client.deploy(BOTH, "sandbox")).ending == ()
    return client


def deployed(outcome: DeployOutcome) -> Done:
    assert isinstance(outcome, Done), outcome
    return outcome


def refused(outcome: DeployOutcome, code: str) -> None:
    assert isinstance(outcome, Refused) and outcome.refusal.code == code, outcome
    assert outcome.refusal.says and outcome.refusal.next


def test_a_kind_left_out_is_deprecated_its_end_moves_both_ways_and_the_file_puts_it_back(db: sysregister.Sreg) -> None:
    pause()
    [end] = deployed(db.deploy(SALE, "sandbox")).ending
    assert (end.kind, end.life) == ("Memo", "deprecated")
    assert timedelta(days=89) <= end_date(end) - datetime.now(timezone.utc) <= timedelta(days=93)
    for asked in (end_date(end) + timedelta(days=90), end_date(end) - timedelta(days=30)):
        pause()
        [moved] = deployed(db.deploy(SALE, "sandbox", ends={"Memo": asked})).ending
        assert end_date(moved) == asked and moved.life == "deprecated"
    pause()
    refused(db.deploy(SALE, "sandbox", ends={"Memo": 1}), Code.KindEndPassed)
    pause()
    assert deployed(db.deploy(BOTH, "sandbox")).ending == ()
    pause()
    refused(db.deploy(BOTH, "sandbox", ends={"Memo": end.ends}), Code.KindNotDeprecated)


def test_a_retired_kind_starts_no_unit_and_no_file_puts_it_back(db: sysregister.Sreg) -> None:
    pause()
    ends = datetime.now(timezone.utc) + timedelta(seconds=15)
    [end] = deployed(db.deploy(SALE, "sandbox", ends={"Memo": ends})).ending
    assert end_date(end) == ends
    while datetime.now(timezone.utc) <= ends + timedelta(seconds=1):
        time.sleep(1)
    with pytest.raises(sysregister.SregRefusal) as start:
        db.kind("Memo").start({"status": "open"})
    assert start.value.code == Code.KindRetired
    pause()
    refused(db.deploy(BOTH, "sandbox"), Code.KindRetired)
