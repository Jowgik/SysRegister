"""An act's refused answer as the SDK gives it (contract 31; ADR 0005 section 5: "words and next step per code"), against a scripted transport.

The refusal carries the front's words, units and suggestions; a code whose unit writes no words carries none; and an answer of contract 30,
which names none of them, is read as before with nothing filled in.
"""

from __future__ import annotations

import httpx
import pytest

from sysregister.answers import ActApplied, Suggestion, act_answer_of, creation_answer_of, move_refused_of
from sysregister.client import Front
from sysregister.errors import EngineRefused, RefusalWords, Repeated, SregRefusal, Unproven, WireError
from sysregister.fields import Fields, Json
from sysregister.ids import issue_id

WORDS: dict[str, Json] = {"says": "a unit breaks the version", "next": "change the unit"}
SAID = RefusalWords("a unit breaks the version", "change the unit")


def asked(status: int, answer: dict[str, Json]) -> None:
    """Asks a front that answers `status` with `answer`."""
    client = httpx.Client(transport=httpx.MockTransport(lambda _request: httpx.Response(status, json=answer)))
    Front("http://front.test", client).checked_contract_version()


def refusal(status: int, answer: dict[str, Json]) -> SregRefusal:
    with pytest.raises(SregRefusal) as raised:
        asked(status, answer)
    return raised.value


def test_a_refused_act_and_its_repeat_carry_the_words_the_units_and_the_suggestions_the_front_answers() -> None:
    transaction, unit = issue_id(), issue_id()
    answer: dict[str, Json] = {"code": "JG1259", **WORDS, "transaction": transaction, "time": 9, "units": [unit], "suggestions": [{"unit": unit, "says": "change its state"}]}
    refused = refusal(409, {"outcome": "refused", **answer})
    assert refused.came == EngineRefused(transaction, 9)
    repeated = refusal(409, {"outcome": "repeated", **answer})
    assert repeated.came == Repeated(transaction, 9)
    for each in (refused, repeated):
        assert (each.code, each.words, each.units, each.suggestions) == ("JG1259", SAID, (unit,), (Suggestion(unit, "change its state"),))


def test_an_unproven_act_carries_its_words_and_names_no_unit() -> None:
    unproven = refusal(403, {"outcome": "unproven", "code": "JG411", **WORDS, "units": [], "suggestions": []})
    assert (unproven.came, unproven.words, unproven.units, unproven.suggestions) == (Unproven(), SAID, None, None)


def test_a_code_whose_unit_writes_no_words_and_an_answer_of_contract_30_carry_none() -> None:
    transaction = issue_id()
    wordless = refusal(409, {"outcome": "refused", "code": "JG600", "says": None, "next": None, "transaction": transaction, "time": 9, "units": [], "suggestions": []})
    assert (wordless.words, wordless.units, wordless.suggestions) == (None, (), ())
    older = refusal(409, {"outcome": "refused", "code": "JG1259", "transaction": transaction, "time": 9})
    assert (older.words, older.units, older.suggestions) == (None, None, None)


def test_a_refused_answer_with_no_transaction_or_a_suggestion_of_another_shape_is_a_wire_error_naming_the_field() -> None:
    with pytest.raises(WireError, match="transaction"):
        asked(409, {"outcome": "refused", "code": "JG1259"})
    with pytest.raises(WireError, match="says"):
        asked(409, {"outcome": "refused", "code": "JG1259", "transaction": issue_id(), "time": 9, "suggestions": [{"unit": issue_id()}]})
    with pytest.raises(WireError, match="none the front names"):
        asked(409, {"outcome": "applied", "transaction": issue_id(), "time": 9})


def test_the_applied_founding_and_deploy_answers_are_read_by_the_decoders_the_contract_makes() -> None:
    transaction, unit, wall = issue_id(), issue_id(), issue_id()
    applied: dict[str, Json] = {"outcome": "applied", "transaction": transaction, "time": 9, "units": [unit], "started": [], "code": None, "says": None, "next": None, "suggestions": []}
    assert act_answer_of(Fields("an act", applied)) == ActApplied(transaction, 9, (unit,), (), None)
    founded = creation_answer_of(Fields("a founding", {**applied, "key": "the key's name"}))
    assert (founded.outcome, founded.key, founded.transaction, founded.code) == ("applied", "the key's name", transaction, None)
    moved = move_refused_of(Fields("a refused move", {"wall": wall, "code": "JG1259", "transaction": transaction, "units": [unit], **WORDS, "suggestions": [{"unit": unit, "says": "change its state"}]}))
    assert (moved.says, moved.next, moved.suggestions) == (WORDS["says"], WORDS["next"], (Suggestion(unit, "change its state"),))
