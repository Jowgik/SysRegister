"""The end of a kind on a wall (design.md 4.7; crates/engine/src/kind_rules/ending).

A kind the definitions no longer hold is deprecated for three months, a window the developer lengthens or shortens, and retired at its
end. Each step is one act of the wall that states, under attributes the engine fixes, which step it is, the kind's name and, for a moved
end, the end. This is the one home of those attributes and of the facts such an act states, in the order of `KindEnd::facts`.
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from datetime import datetime, timedelta, timezone

from . import carried
from .answers import KindEnd
from .base import SregError
from .fact import ActFactAsk, NumberValue, TextValue, TimeValue
from .ids import Id

STEP = Id("01950000-0000-7000-8000-000000000108")
KIND = Id("01950000-0000-7000-8000-000000000109")
ENDS = Id("01950000-0000-7000-8000-00000000010a")

_EPOCH = datetime(1970, 1, 1, tzinfo=timezone.utc)
_MICROSECOND = timedelta(microseconds=1)


@dataclass(frozen=True)
class Deprecated:
    """The kind is deprecated: it ends three months after the act's recorded time."""


@dataclass(frozen=True)
class EndsAt:
    """The deprecated kind ends at this time, in microseconds since 1970, in place of the end it had."""

    at: int


@dataclass(frozen=True)
class Kept:
    """The deprecated kind is in force again, with no end."""


EndStep = Deprecated | EndsAt | Kept
"""Which step of a kind's end an act takes (`EndStep`)."""


def end_facts(kind: str, step: EndStep) -> tuple[ActFactAsk, ...]:
    """The facts the act states, in the order the engine writes them (`KindEnd::facts`)."""
    named = ActFactAsk(KIND, TextValue(kind))
    match step:
        case Deprecated():
            return (ActFactAsk(STEP, NumberValue(1)), named)
        case EndsAt(at):
            return (ActFactAsk(STEP, NumberValue(2)), named, ActFactAsk(ENDS, TimeValue(at)))
        case Kept():
            return (ActFactAsk(STEP, NumberValue(3)), named)


def changes_kinds(facts: Sequence[ActFactAsk]) -> bool:
    """Whether the facts an act's action states change the wall's kinds, by the version they carry or the step of a kind's end they take:
    such an act is the operation Declare (`Content::carries_kind`)."""
    return any(each.attribute in (carried.ACT, STEP) for each in facts)


class KindEndNotATime(SregError):
    """The `datetime` given as a kind's end names no time zone, so it is no one time."""

    def __init__(self, kind: str) -> None:
        super().__init__(f"the end given for the kind {kind} names no time zone: give a datetime with a tzinfo, or microseconds since 1970 as an int")
        self.kind = kind


@dataclass(frozen=True)
class AskedEnd:
    """One kind and the end asked for it, in microseconds since 1970."""

    kind: str
    at: int


def asked_ends(asked: Mapping[str, datetime | int]) -> tuple[AskedEnd, ...]:
    """Every end asked, in microseconds."""
    ends: list[AskedEnd] = []
    for kind, at in asked.items():
        if isinstance(at, int):
            ends.append(AskedEnd(kind, at))
        elif at.utcoffset() is None:
            raise KindEndNotATime(kind)
        else:
            ends.append(AskedEnd(kind, (at - _EPOCH) // _MICROSECOND))
    return tuple(ends)


def ends_to_move(asked: Sequence[AskedEnd], ending: Sequence[KindEnd]) -> tuple[AskedEnd, ...]:
    """The ends of `asked` the wall does not hold yet, beside those its answer shows (`ending`): a deploy signs one act for each."""
    held = {(each.kind, each.ends) for each in ending}
    return tuple(each for each in asked if (each.kind, each.at) not in held)


def end_date(end: KindEnd) -> datetime:
    """The day and time a kind retires, or retired, in UTC."""
    return _EPOCH + timedelta(microseconds=end.ends)
