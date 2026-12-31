"""The generated answer decoders for the contract 32 fields: an applied act's first marker and started units, a kind
fact's required and unique marks, and a rule's file form."""

from __future__ import annotations

from sysregister.answers import ActApplied, act_answer_of, organization_kinds_of
from sysregister.fields import Fields, Json
from sysregister.ids import issue_id


def test_the_generated_decoders_hold_the_contract_32_fields() -> None:
    transaction, unit, wall, state = issue_id(), issue_id(), issue_id(), issue_id()
    applied = act_answer_of(
        Fields(
            "an act",
            {"outcome": "applied", "transaction": transaction, "time": 9, "units": [unit], "started": [unit], "first": True},
        )
    )
    assert isinstance(applied, ActApplied)
    assert (applied.started, applied.first) == ((unit,), True)
    form: dict[str, Json] = {"left": {"fact": "status"}, "operator": "equal", "right": {"value": {"type": "text", "value": "x"}}}
    read = organization_kinds_of(
        Fields(
            "kinds",
            {
                "wall": wall,
                "kinds": [
                    {
                        "class": 1,
                        "class_name": "entity",
                        "name": "Note",
                        "version": 1,
                        "transaction": transaction,
                        "carried": "declared",
                        "facts": [
                            {
                                "attribute": state,
                                "name": "status",
                                "type": "text",
                                "required": True,
                                "unique": "exact",
                                "sensitive": False,
                            }
                        ],
                        "record": {
                            "access": "open",
                            "state": state,
                            "first": "draft",
                            "steps": [],
                            "rules": [{"left": "l", "operator": "equal", "right": "r", "reads_time": False, "form": form}],
                        },
                    }
                ],
            },
        )
    )
    [fact] = read.kinds[0].facts
    assert (fact.required, fact.unique) == (True, "exact")
    record = read.kinds[0].record
    assert record is not None
    [rule] = record.rules
    assert rule.form == form
