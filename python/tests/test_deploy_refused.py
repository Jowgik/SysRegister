"""A deploy's answer is told by its body, never by its status: the front answers a refused step under its code's own class status
(crates/serve/src/deploy/route.rs), and a refusal of the request itself is the body with a `code` at its top."""

from __future__ import annotations

import asyncio

import pytest

from sysregister.developer import Refused
from sysregister.errors import FrontRefused, SregRefusal
from sysregister.ids import issue_id

from .test_aio_developer import connect as connect_async
from .test_developer import DEFINITIONS, ENV_WALL, DeployFront, connect, deploy_answer

STATUSES = (400, 403, 404, 409, 500)


@pytest.mark.parametrize("status", STATUSES)
def test_a_step_refused_under_any_status_is_the_deploys_outcome_with_what_was_applied_before_it(status: int) -> None:
    unit, applied, transaction = issue_id(), issue_id(), issue_id()
    refused = {"wall": ENV_WALL, "code": "JG0900", "transaction": transaction, "units": [unit]}
    answer = deploy_answer(applied=[{"wall": ENV_WALL, "transaction": applied}], refused=refused)
    blocking = connect(DeployFront([(status, answer)])).deploy(DEFINITIONS, "sandbox", "the first release")
    awaited = asyncio.run(connect_async(DeployFront([(status, answer)])).deploy(DEFINITIONS, "sandbox", "the first release"))
    for outcome in (blocking, awaited):
        assert isinstance(outcome, Refused) and outcome.calls == 1
        assert (outcome.refusal.code, outcome.refusal.transaction, outcome.refusal.units) == ("JG0900", transaction, (unit,))
        assert [each.transaction for each in outcome.applied] == [applied]


@pytest.mark.parametrize("status", STATUSES)
def test_a_body_with_a_code_at_its_top_is_a_refusal_of_the_request_under_any_status(status: int) -> None:
    said: dict[str, object] = {"code": "JG0900", "says": "the front refuses", "next": "ask again"}
    with pytest.raises(SregRefusal) as raised:
        connect(DeployFront([(status, said)])).deploy(DEFINITIONS, "sandbox", "the first release")
    assert (raised.value.code, raised.value.status, raised.value.came) == ("JG0900", status, FrontRefused())
