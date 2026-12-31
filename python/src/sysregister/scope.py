"""Made by crates/contract/src/sdk_scope.rs from the engine's one layout of a clause (`Clause::parts`): never edited by hand.

Written again by the program sdk-codes (crates/contract/src/bin/sdk_codes.rs), run at the repository's root.
"""

from __future__ import annotations

from collections.abc import Iterable
from dataclasses import dataclass
from typing import Final

from .ids import Id
from .put import Put
from .rules import Rule, put_rule


@dataclass(frozen=True)
class KindClause:
    """Every unit the act touches is of the kind named."""

    kind: str


@dataclass(frozen=True)
class FieldsClause:
    """Every fact the act states is one of these attributes; a read opens these and no other."""

    fields: tuple[Id, ...]


@dataclass(frozen=True)
class HoldsClause:
    """The rule holds of every unit the act starts or changes, as the act leaves it."""

    rule: Rule


@dataclass(frozen=True)
class MovesClause:
    """The act moves at most this amount of the measure, in minor units, over all its transfers."""

    measure: Id
    at_most: int


Clause = KindClause | FieldsClause | HoldsClause | MovesClause
"""One limit of a grant. An act that goes beyond it is refused."""


@dataclass(frozen=True)
class OpenScope:
    """The scope that limits nothing."""


@dataclass(frozen=True)
class LimitedScope:
    """The scope within every clause it holds: at least one."""

    first: Clause
    rest: tuple[Clause, ...]


Scope = OpenScope | LimitedScope
"""What a grant's holder may do with it: all its operation does, or only what every clause admits."""

OPEN: Final = OpenScope()
"""The scope that limits nothing."""


def within(first: Clause, *rest: Clause) -> LimitedScope:
    """The scope within every clause given: at least one."""
    return LimitedScope(first, rest)


def _put_ids(put: Put, ids: Iterable[Id]) -> None:
    """The ids as the engine holds a set of them: each once, in order."""
    held = sorted(set(ids))
    put.count(len(held))
    for each in held:
        put.id(each)


def _put_clause(put: Put, clause: Clause) -> None:
    match clause:
        case KindClause():
            put.number(1)
            put.text(clause.kind)
        case FieldsClause():
            put.number(2)
            _put_ids(put, clause.fields)
        case HoldsClause():
            put.number(3)
            put_rule(put, clause.rule)
        case MovesClause():
            put.number(4)
            put.id(clause.measure)
            put.number(clause.at_most)


def scope_bytes(scope: Scope) -> bytes:
    """The scope's bytes, as a signed command holds them (`Clauses::encode`): the count of its clauses, then each clause's number and parts."""
    match scope:
        case OpenScope():
            clauses: tuple[Clause, ...] = ()
        case LimitedScope(first, rest):
            clauses = (first, *rest)
    put = Put().count(len(clauses))
    for clause in clauses:
        _put_clause(put, clause)
    return put.done()
