"""The joined contract 32 changes in the Python SDK hands: start and act first markers, repeated refusal attempt history,
erasure confirmations, and the keys route with metadata."""

from __future__ import annotations

import httpx
import pytest

from sysregister.body import Erasure, erasures_of
from sysregister.client import Front
from sysregister.errors import RefusalHistory, RefusalWords, SregRefusal, WireError
from sysregister.fields import Fields, Json
from sysregister.ids import issue_id
from sysregister.names import attribute_of

WALL = issue_id()
WORDS: dict[str, Json] = {"says": "a unit breaks the version", "next": "change the unit"}
SAID = RefusalWords("a unit breaks the version", "change the unit")


def asked(status: int, answer: dict[str, Json]) -> None:
    client = httpx.Client(transport=httpx.MockTransport(lambda _request: httpx.Response(status, json=answer)))
    Front("http://front.test", client).checked_contract_version()


def refusal(status: int, answer: dict[str, Json]) -> SregRefusal:
    with pytest.raises(SregRefusal) as raised:
        asked(status, answer)
    return raised.value


def test_an_act_answer_carries_its_first_marker_and_a_repeated_refusal_carries_its_attempt_history() -> None:
    transaction, actor = issue_id(), issue_id()
    answer: dict[str, Json] = {"code": "JG1259", **WORDS, "transaction": transaction, "time": 9, "first": True, "units": [], "suggestions": []}
    refused = refusal(409, {"outcome": "refused", **answer})
    assert refused.first is True and refused.history is None
    repeated = refusal(
        409,
        {"outcome": "repeated", **answer, "first": False, "count": 3, "firstTime": 5, "lastTime": 12, "actor": actor},
    )
    assert repeated.first is False
    assert repeated.history == RefusalHistory(count=3, first_time=5, last_time=12, actor=actor)


def test_an_older_refusal_answer_without_a_first_marker_or_history_reads_with_nothing_filled_in() -> None:
    transaction = issue_id()
    refused = refusal(409, {"outcome": "refused", "code": "JG1259", "transaction": transaction, "time": 9, "units": [], "suggestions": []})
    assert refused.first is None and refused.history is None
    repeated = refusal(409, {"outcome": "repeated", "code": "JG1259", "transaction": transaction, "time": 9, "units": [], "suggestions": []})
    assert repeated.first is None and repeated.history is None


def test_the_erasure_body_helper_carries_the_developers_confirmations() -> None:
    unit = issue_id()
    body = erasures_of(WALL, (Erasure(unit, "email", confirmations=("I understand the value is destroyed",)),))
    assert body == [{"unit": unit, "facts": [attribute_of(WALL, "email")], "confirmations": ["I understand the value is destroyed"]}]


def test_an_erasure_without_a_confirmation_is_sent_with_an_empty_list() -> None:
    unit = issue_id()
    body = erasures_of(WALL, (Erasure(unit, "email"),))
    assert body[0]["confirmations"] == []
