"""A deploy whose file leaves a kind out deprecates it, puts back one the file holds again, and moves the end of a deprecated kind (design.md
4.7): every call says the caller signs those steps, each act is the operation Declare over the engine's own attributes, and the outcome names
each kind that ends with its end."""

from __future__ import annotations

import json
from datetime import datetime, timedelta, timezone

import pytest

from sysregister import Code, KindEnd, KindEndNotATime, Operation, end_date
from sysregister.command import Content, called
from sysregister.deploy import deploy_answer_of
from sysregister.developer import Done, Refused
from sysregister.errors import WireError
from sysregister.fact import ActFactAsk, NumberValue, TextValue, TimeValue, encode_value
from sysregister.fields import Fields, parse_json
from sysregister.ids import id_bytes, issue_id
from sysregister.kind_end import ENDS, KIND, STEP, Deprecated, EndsAt, Kept, end_facts
from sysregister.octets import from_base64

from .test_developer import DEFINITIONS, ENV_WALL, WALL, DeployFront, connect, deploy_answer

END = datetime(2027, 3, 29, tzinfo=timezone.utc)
LATER = datetime(2027, 6, 30, 12, tzinfo=timezone(timedelta(hours=6)))


def micros(at: datetime) -> int:
    return int(at.timestamp()) * 1_000_000


def step(act: str, kind: str) -> dict[str, object]:
    """A step as the front writes it: every field there, the ones the act does not use empty."""
    return {"act": act, "wall": ENV_WALL, "project": WALL, "reason": f"{act}s {kind}", "attributes": [], "kind": kind, "version": 0, "class": 0, "body": "", "declaring": ""}


def ending(at: datetime, life: str = "deprecated") -> dict[str, object]:
    return {"left_out": [], "ending": [{"kind": "Memo", "life": life, "ends": micros(at)}]}


def commands(body: dict[str, object]) -> list[bytes]:
    """The bytes of each act a call carries, each of them the environment wall's."""
    acts = body["acts"]
    assert isinstance(acts, list)
    assert all(each["wall"] == ENV_WALL for each in acts)
    return [from_base64(each["command"]) for each in acts]


def test_a_deploy_signs_the_deprecation_the_front_asks_and_names_the_kind_with_its_end() -> None:
    front = DeployFront([(200, deploy_answer(next=[step("deprecate", "Memo")])), (200, deploy_answer(applied=[{"wall": ENV_WALL, "transaction": issue_id()}], done=True, kind_ends=ending(END)))])
    outcome = connect(front).deploy(DEFINITIONS, "sandbox", "moves the end of Memo", ends_kinds=True)
    assert isinstance(outcome, Done) and outcome.calls == 2
    assert outcome.ending == (KindEnd("Memo", "deprecated", micros(END)),)
    assert end_date(outcome.ending[0]) == END
    assert [body["ends_kinds"] for body in front.bodies] == [True, True]
    [command] = commands(front.bodies[1])
    assert id_bytes(STEP) in command and id_bytes(KIND) in command and id_bytes(ENDS) not in command
    assert b"Memo" in command and b"deprecates Memo" in command


def test_a_deploy_signs_the_step_that_puts_a_kind_back_and_names_no_end() -> None:
    front = DeployFront([(200, deploy_answer(next=[step("keep", "Memo")], kind_ends=ending(END))), (200, deploy_answer(done=True))])
    outcome = connect(front).deploy(DEFINITIONS, "sandbox", "moves the end of Memo", ends_kinds=True)
    assert isinstance(outcome, Done) and outcome.ending == ()
    [command] = commands(front.bodies[1])
    assert id_bytes(STEP) in command and b"keeps Memo" in command


@pytest.mark.parametrize("asked", [LATER, micros(LATER)])
def test_an_end_asked_is_moved_once_the_environment_holds_the_file(asked: datetime | int) -> None:
    front = DeployFront([(200, deploy_answer(next=[step("deprecate", "Memo")])), (200, deploy_answer(done=True, kind_ends=ending(END))), (200, deploy_answer(done=True, kind_ends=ending(LATER)))])
    outcome = connect(front).deploy(DEFINITIONS, "sandbox", "moves the end of Memo", ends={"Memo": asked}, ends_kinds=True)
    assert isinstance(outcome, Done) and outcome.calls == 3 and end_date(outcome.ending[0]) == LATER
    [command] = commands(front.bodies[2])
    assert id_bytes(ENDS) in command and encode_value(TimeValue(micros(LATER))) in command and b"moves the end of Memo" in command


def test_an_end_the_environment_holds_already_is_signed_for_no_second_time() -> None:
    front = DeployFront([(200, deploy_answer(done=True, kind_ends=ending(LATER, "retired")))])
    outcome = connect(front).deploy(DEFINITIONS, "sandbox", "moves the end of Memo", ends={"Memo": LATER}, ends_kinds=True)
    assert isinstance(outcome, Done) and outcome.calls == 1 and outcome.ending[0].life == "retired"


@pytest.mark.parametrize("code", [Code.KindEndPassed, Code.KindRetired, Code.KindDeprecated, Code.KindNotDeprecated])
def test_a_refused_step_ends_the_deploy_with_the_engines_code_and_words(code: str) -> None:
    refused = {"wall": ENV_WALL, "code": code, "says": "what it says", "next": "what to do", "transaction": issue_id(), "units": [], "suggestions": []}
    front = DeployFront([(200, deploy_answer(done=True, kind_ends=ending(END))), (409, deploy_answer(refused=refused, kind_ends=ending(END)))])
    outcome = connect(front).deploy(DEFINITIONS, "sandbox", "moves the end of Memo", ends={"Memo": 1}, ends_kinds=True)
    assert isinstance(outcome, Refused)
    assert (outcome.refusal.code, outcome.refusal.says, outcome.refusal.next) == (code, "what it says", "what to do")
    assert outcome.ending[0].ends == micros(END)


def test_an_end_with_no_time_zone_is_refused_before_any_call() -> None:
    front = DeployFront([])
    with pytest.raises(KindEndNotATime):
        connect(front).deploy(DEFINITIONS, "sandbox", "moves the end of Memo", ends={"Memo": datetime(2027, 6, 30)}, ends_kinds=True)
    assert front.bodies == []


def test_each_step_states_the_engines_number_and_attributes_and_is_the_operation_declare() -> None:
    kind = ActFactAsk(KIND, TextValue("Memo"))
    assert end_facts("Memo", Deprecated()) == (ActFactAsk(STEP, NumberValue(1)), kind)
    assert end_facts("Memo", EndsAt(7)) == (ActFactAsk(STEP, NumberValue(2)), kind, ActFactAsk(ENDS, TimeValue(7)))
    assert end_facts("Memo", Kept()) == (ActFactAsk(STEP, NumberValue(3)), kind)
    for taken in (Deprecated(), EndsAt(7), Kept()):
        assert called(Content(issue_id(), "ends", action_facts=end_facts("Memo", taken))) == [Operation.DECLARE]


def test_an_end_of_a_life_the_contract_does_not_name_is_refused() -> None:
    parsed = parse_json(json.dumps(deploy_answer(done=True, kind_ends=ending(END, "paused"))))
    with pytest.raises(WireError):
        deploy_answer_of(Fields("an answer", parsed))
