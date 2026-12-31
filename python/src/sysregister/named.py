"""Units written and read by kind and fact names (crates/front/src/byname.rs; ADR 0005 section 5).

A developer writes `{"status": "draft", "price": 500}`; the engine states facts by attribute ids. The front turns a body written with
names into the body the engine reads (`POST /v1/walls/{wall}/acts/named`), and the developer signs the text it answers, so the front
holds no secret and signs nothing. This file writes the body the developer's call stands for and checks the hash of the front's
translation. A unit's answer by name is in `answers`, made from the contract, and is named here as before.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass

from .answers import (
    KindUnit as KindUnit,
    KindUnits as KindUnits,
    NamedFactState as NamedFactState,
    NamedUnit as NamedUnit,
    NamedVersion as NamedVersion,
    NamedVersionFact as NamedVersionFact,
    StatedFact as StatedFact,
    Translation as Translation,
    UnstatedFact as UnstatedFact,
    kind_units_of as kind_units_of,
    named_unit_of as named_unit_of,
    translation_of as translation_of,
)
from .body import Written, body_hash, empty_body, print_body
from .command import Operation
from .declaration import limits_name
from .definitions import Defined, declaration_of
from .base import SregError
from .fact import Stance
from .fields import Fields
from .ids import Id
from .names import attribute_of
from .octets import I64_LEAST, I64_MOST


@dataclass(frozen=True)
class Amount:
    """An amount in minor units (cents, paisa)."""

    minor: int


@dataclass(frozen=True)
class Time:
    """A time in microseconds since 1970."""

    micros: int


@dataclass(frozen=True)
class Decimal:
    """A decimal as its text, such as "12.50"."""

    text: str


TypedInput = Amount | Time | Decimal

FactInput = str | bool | int | bytes | TypedInput
"""What a developer gives for a fact: a text, a yes or no, a whole number, bytes, or a value they named the type of."""


class FactValueMismatch(SregError):
    """A value is given for a fact in a type other than the one the definitions declare the fact as."""

    def __init__(self, fact: str, declared: str, given: str) -> None:
        super().__init__(f"the fact {fact} is declared as {declared} in the definitions, and {given} was given")
        self.fact = fact
        self.declared = declared
        self.given = given


class FactValueUnwritable(SregError):
    """A value the body cannot hold."""

    def __init__(self, fact: str, why: str) -> None:
        super().__init__(f"the value of the fact {fact} cannot be written: {why}")
        self.fact = fact
        self.why = why


class FactNamesNeeded(SregError):
    """No fact names were given for a read and the definitions the client holds name no such kind."""

    def __init__(self, kind: str) -> None:
        super().__init__(f"no fact names were given and the definitions the client holds name no kind {kind}: give the names to read")
        self.kind = kind


class TranslationHashWrong(SregError):
    """The front's translated body does not hash to the hash it answered."""

    def __init__(self) -> None:
        super().__init__("the front's translated body does not hash to the hash it answered; the act is not signed")


def _whole(fact: str, given: int) -> int:
    if given < I64_LEAST or given > I64_MOST:
        raise FactValueUnwritable(fact, "a whole number is held in 64 bits")
    return given


def body_value_of(name: str, given: FactInput, declared: str | None) -> dict[str, object]:
    """The body's value of what the developer gave for the fact `name`: typed by the definitions when they declare the fact, by its Python type otherwise."""
    match given:
        case Amount(minor):
            if declared is not None and declared != "amount":
                raise FactValueMismatch(name, declared, "amount")
            return {"type": "amount", "value": _whole(name, minor)}
        case Time(micros):
            if declared is not None and declared != "time":
                raise FactValueMismatch(name, declared, "time")
            return {"type": "time", "value": _whole(name, micros)}
        case Decimal(text):
            if declared is not None and declared != "decimal":
                raise FactValueMismatch(name, declared, "decimal")
            return {"type": "decimal", "value": text}
        case bool():
            if declared is None or declared == "yes_no":
                return {"type": "yes_no", "value": given}
            raise FactValueMismatch(name, declared, "a yes or no")
        case str():
            if declared is None or declared == "text":
                return {"type": "text", "value": given}
            if declared == "decimal":
                return {"type": "decimal", "value": given}
            raise FactValueMismatch(name, declared, "text")
        case int():
            whole = _whole(name, given)
            if declared is None or declared == "number":
                return {"type": "number", "value": whole}
            if declared == "amount":
                return {"type": "amount", "value": whole}
            if declared == "time":
                return {"type": "time", "value": whole}
            raise FactValueMismatch(name, declared, "a whole number")
        case bytes():
            if declared is None or declared == "bytes":
                return {"type": "bytes", "value": list(given)}
            raise FactValueMismatch(name, declared, "bytes")


def facts_of(facts: Mapping[str, FactInput], defined: Defined | None, stance: Stance = "assert") -> list[dict[str, object]]:
    """The facts of a body's part by name, each value typed by the definitions when they declare the fact, each stated with `stance`."""
    written: list[dict[str, object]] = []
    for name, given in facts.items():
        declaration = None if defined is None else declaration_of(defined, attribute_of(defined.project, name))
        declared = None if declaration is None else limits_name(declaration.limits)
        written.append({"name": name, "value": body_value_of(name, given, declared), "stance": stance})
    return written


def start_part(kind: str, facts: Mapping[str, FactInput], defined: Defined | None) -> dict[str, object]:
    """One unit a body starts: its kind by name and its facts."""
    return {"kind": kind, "facts": facts_of(facts, defined)}


def change_part(unit: Id, facts: Mapping[str, FactInput], defined: Defined | None, stance: Stance = "assert") -> dict[str, object]:
    """One unit a body changes: the facts it states, or takes back when `stance` is retract."""
    return {"target": {"unit": unit}, "facts": facts_of(facts, defined, stance)}


def read_part(unit: Id, version: int) -> dict[str, object]:
    """The version of a unit the act read before it asked: the engine refuses the act, JG1390, when the unit has moved past it."""
    return {"unit": unit, "version": version}


def start_body(reason: str, kind: str, facts: Mapping[str, FactInput], defined: Defined | None) -> Written:
    """A body that starts one unit of `kind` stating `facts`; its operation is Start."""
    body = empty_body(reason)
    body["starts"] = [start_part(kind, facts, defined)]
    return Written(print_body(body), Operation.START)


def change_body(reason: str, unit: Id, facts: Mapping[str, FactInput], defined: Defined | None, expect: int | None = None) -> Written:
    """A body that states `facts` of the unit `unit`; its operation is State. With `expect`, it names the version of the unit it read."""
    body = empty_body(reason)
    body["changes"] = [change_part(unit, facts, defined)]
    if expect is not None:
        body["reads"] = [read_part(unit, expect)]
    return Written(print_body(body), Operation.STATE)


Translated = Translation
"""The front's translation of a body written with names, its hash checked against its text (`translated_of`)."""


def translated_of(fields: Fields) -> Translated:
    """The answer of `POST /v1/walls/{wall}/acts/named`, its hash checked against its text here."""
    translated = translation_of(fields)
    if translated.hash != body_hash(translated.body):
        raise TranslationHashWrong()
    return translated
