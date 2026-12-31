"""A grant given within a scope (ADR 0009; ADR 0005 section 4).

The bytes the SDK writes for a grant open, within each clause the engine holds, within all four and for a read are held equal, byte for
byte, to what the engine wrote for the same grant (crates/front/tests/bytes_scope.rs writes the file this reads), so a scope a developer
states is the scope the engine reads. Nothing here is a typed expectation of bytes.
"""

from __future__ import annotations

from sysregister.claim import Signer
from sysregister.client import Applied
from sysregister.command import Content, Operation, called, command_hash, sign_command_under
from sysregister.fact import TextValue
from sysregister.grants import Grants, grant_content
from sysregister.ids import Id, issue_id, parse_id
from sysregister.key import OriginKey, Place
from sysregister.octets import from_base64
from sysregister.rules import ConstantOperand, FactOperand, FactRuleValue, Rule
from sysregister.scope import OPEN, Clause, FieldsClause, HoldsClause, KindClause, MovesClause, Scope, scope_bytes, within

from .support import Json, same_bytes, written


def object_of(value: Json, what: str) -> dict[str, Json]:
    if not isinstance(value, dict):
        raise AssertionError(f"{what} is no object")
    return value


def list_of(value: Json, what: str) -> list[dict[str, Json]]:
    if not isinstance(value, list):
        raise AssertionError(f"{what} is no list")
    return [object_of(each, what) for each in value]


def text_of(held: dict[str, Json], name: str) -> str:
    found = held[name]
    if not isinstance(found, str):
        raise AssertionError(f"{name} is no text")
    return found


def number_of(held: dict[str, Json], name: str) -> int:
    found = held[name]
    if isinstance(found, bool) or not isinstance(found, int):
        raise AssertionError(f"{name} is no whole number")
    return found


def id_of(held: dict[str, Json], name: str) -> Id:
    return parse_id(text_of(held, name))


def clause_of(held: dict[str, Json]) -> Clause:
    """The clause the engine's input names, stated as a developer states it: the ids in the order given, one of them twice."""
    named = text_of(held, "clause")
    if named == "kind":
        return KindClause(text_of(held, "kind"))
    if named == "fields":
        return FieldsClause(tuple(id_of(each, "value") for each in list_of(held["fields"], "fields")))
    if named == "holds":
        return HoldsClause(Rule(FactOperand("unit", id_of(held, "attribute"), "text"), "equal", ConstantOperand(FactRuleValue(TextValue(text_of(held, "text"))))))
    if named == "moves":
        return MovesClause(id_of(held, "measure"), number_of(held, "at_most"))
    raise AssertionError(f"the engine wrote a clause this test does not know: {named}")


def scope_of(clauses: list[Clause]) -> Scope:
    if not clauses:
        return OPEN
    return within(clauses[0], *clauses[1:])


def test_a_grant_within_a_scope_is_the_bytes_the_engine_writes_for_every_clause_it_holds() -> None:
    engine = object_of(written("grant_scopes.json"), "grant_scopes.json")
    wall = id_of(engine, "wall")
    signer = Signer(OriginKey(from_base64(text_of(engine, "secret"))), Place(wall, id_of(engine, "origin"), id_of(engine, "key"), id_of(engine, "agent")))
    seen: set[str] = set()
    grants = list_of(engine["grants"], "grants")
    assert len(grants) == 7, "the engine wrote an open grant, one within all four clauses, one within each and one read"
    for each in grants:
        stated = list_of(each["clauses"], "clauses")
        names = [text_of(clause, "clause") for clause in stated]
        seen.update(names)
        what = f"a grant within {names}"
        scope = scope_of([clause_of(clause) for clause in stated])
        same_bytes(scope_bytes(scope), from_base64(text_of(each, "scope")), f"{what}: its scope")
        content, _node = grant_content(wall, id_of(each, "transaction"), text_of(engine, "reason"), Operation(number_of(each, "operation")), [id_of(engine, "holder")], scope)
        same_bytes(command_hash(content), from_base64(text_of(each, "hash")), f"{what}: the hash its claim signs")
        made = sign_command_under(signer, content, id_of(engine, "claim"))
        same_bytes(made.data, from_base64(text_of(each, "command")), f"{what}: its command")
    assert seen == {"kind", "fields", "holds", "moves"}, "every clause was held equal"


def test_create_sends_the_scope_it_is_given_a_read_grant_among_them_and_an_open_one_when_none_is_named() -> None:
    sent: list[Content] = []
    signer = Signer(OriginKey(bytes(range(32))), Place(issue_id(), issue_id(), issue_id(), issue_id()))

    def send(_signer: Signer, content: Content, _key: str | None) -> Applied:
        sent.append(content)
        return Applied(content.transaction, 1)

    grants = Grants(lambda: signer, send)
    scope = within(FieldsClause((issue_id(),)))
    grants.create(Operation.READ, [issue_id()], scope=scope)
    grants.create(Operation.STATE, [issue_id()])
    assert [called(content) for content in sent] == [[Operation.GRANT], [Operation.GRANT]]
    assert [[grant.scope_bytes for grant in content.grants] for content in sent] == [[scope_bytes(scope)], [scope_bytes(OPEN)]]
    assert scope_bytes(scope) != scope_bytes(OPEN), "a limited scope is never written as an open one"
