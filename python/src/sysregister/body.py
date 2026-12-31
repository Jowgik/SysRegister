"""The developer's signed JSON body (ADR 0004, ADR 0005 section 5; crates/engine/src/body.rs).

An act written as JSON naming every part, each list present even when empty, and nothing else. The engine translates it once into the
command it runs, so the stored command's bytes have one owner, the engine's parser, and the SDK writes no binary form of them. The
claim signs the leaf of the body's exact bytes (`Written::hash_of`), and the act is sent as the same text.
"""

from __future__ import annotations

import json
from collections.abc import Sequence
from dataclasses import dataclass
from typing import TypedDict

from .command import Operation
from .ids import Id
from .leaf import Domain, f_bytes, f_text, leaf
from .names import attribute_of

BODY_TAG = "jowgik.body.hash.1"


class BodyErasure(TypedDict):
    """An erasure as the body writes it (`ErasureBody`, ADR 0012 step 2): the unit, the attribute ids of the sensitive facts whose
    values' keys are destroyed, and the developer's confirmations for the dangerous erasure. The body's `erasures` is a list of these
    (contract 15); a body without it is contract 14's."""

    unit: str
    facts: list[str]
    confirmations: list[str]


@dataclass(frozen=True)
class Erasure:
    """An erasure as a developer asks it: the unit and the names of its sensitive facts, `first` and any `others`, so one that names no
    fact cannot be made (the engine's JG1707), and `confirmations`, the developer's confirmation texts the engine requires (at least
    one, each non-blank)."""

    unit: Id
    first: str
    others: tuple[str, ...] = ()
    confirmations: tuple[str, ...] = ()


def erasures_of(project: Id, erasures: tuple[Erasure, ...]) -> list[BodyErasure]:
    """The body part of `erasures`, each fact name turned into the attribute the project `project` gives it (`attribute_of`) and its
    confirmations carried as the engine requires."""
    return [
        {
            "unit": each.unit,
            "facts": [attribute_of(project, name) for name in (each.first, *each.others)],
            "confirmations": list(each.confirmations),
        }
        for each in erasures
    ]


def body_hash(text: str) -> bytes:
    """The hash a claim signs for a body's exact text: the leaf of its bytes under the body tag (`Written::hash_of`)."""
    return leaf(Domain.COMMAND, [f_text(BODY_TAG), f_bytes(text.encode("utf-8"))])


def empty_body(reason: str) -> dict[str, object]:
    """A body that asks for nothing: its reason and every part present, empty, in the order the engine's parser lists them."""
    return {
        "declarations": [],
        "kinds_declared": [],
        "nodes_begun": [],
        "reason": reason,
        "transfers": [],
        "starts": [],
        "changes": [],
        "reads": [],
        "joins": [],
        "leaves": [],
        "keys_begun": [],
        "keys_ended": [],
        "trigger_facts": [],
        "trigger_under": "generic",
        "action_facts": [],
        "transaction_facts": [],
        "transaction_under": "generic",
        "call": "nothing",
    }


def print_body(body: dict[str, object]) -> str:
    """The JSON text of a body: compact, whole numbers of any size written exactly."""
    return json.dumps(body, separators=(",", ":"), ensure_ascii=False)


class Written:
    """The text a body is written as, and the operation or mixed operations it calls: what the proof of the act names."""

    __slots__ = ("text", "operation")

    def __init__(self, text: str, operation: Operation | Sequence[Operation]) -> None:
        self.text = text
        self.operation = operation
