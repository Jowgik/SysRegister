"""An organization's creation act (crates/front/src/founding.rs, crates/engine/src/command.rs `Founding`).

The act starts the organization's first agent under the Agent kind it carries, declares the attribute the kind states its state by, and
begins one grant node for each operation, each granting the first agent the operation within no clause. The engine's encoder is the one
owner of these bytes; this is written from it field for field and held equal to the bytes it writes by the byte check.
"""

from __future__ import annotations

from dataclasses import dataclass

from . import carried
from ._words import AGENT_KIND_VERSION
from .bodies import CreationBody, Environment
from .claim import Signer, put_received
from .command import COMMAND_TAG, Operation, action_of
from .declaration import FactDeclaration, TextClass, TextLimits, declaration_fields, put_declaration
from .fact import encode_value, fact_type_number
from .ids import Id
from .node_id import begun_node_id
from .key import Place
from .leaf import Domain, Field, f_absent, f_bytes, f_count, f_id, f_int, f_text, leaf
from .octets import to_base64
from .put import Put
from .scope import OPEN, scope_bytes
from .shelf import Facets, KindClass, agent_body

GRANT_KIND = "grant"
GRANT_KIND_VERSION = 1
AGENT_KIND = "Agent"

STATE_ATTRIBUTE = Id("01950000-0000-7000-8000-000000000c01")
"""The attribute every unit of a founded wall states its state by, the same on every wall (`STATE`)."""

_GRANTED = (
    Operation.START,
    Operation.STATE,
    Operation.RETRACT,
    Operation.JOIN,
    Operation.LEAVE,
    Operation.TRANSFER,
    Operation.DECLARE,
    Operation.END,
    Operation.CREATE,
    Operation.BEGIN_KEY,
    Operation.END_KEY,
    Operation.GRANT,
    Operation.READ,
    Operation.ERASE,
)

OPEN_SCOPE = scope_bytes(OPEN)
"""The bytes of an open grant's scope, which a founding gives every one of its grants."""


@dataclass(frozen=True)
class CreationInput:
    """What a creation is made from: the key's place on the wall, its signer, and the ids the act makes."""

    place: Place
    signer: Signer
    transaction: Id
    claim: Id
    reason: str


def state_declaration() -> FactDeclaration:
    """The text attribute the Agent kind states its state by, declared with the widest limits a text takes."""
    return FactDeclaration(
        STATE_ATTRIBUTE,
        TextLimits(0, 1_048_576, (TextClass.DIGIT, TextClass.LETTER, TextClass.SPACE, TextClass.PUNCTUATION)),
        "optional",
    )


def _agent_kind_body() -> bytes:
    return agent_body("open", Facets(state=STATE_ATTRIBUTE, first="active"), "not_sensitive")


@dataclass(frozen=True)
class _CarriedFact:
    attribute: Id
    type_number: int
    content: bytes


def _carried_facts(wall: Id) -> list[_CarriedFact]:
    agent_kind = carried.CarriedVersion(wall, AGENT_KIND, AGENT_KIND_VERSION, int(KindClass.AGENT), _agent_kind_body())
    return [_CarriedFact(each.attribute, fact_type_number(each.value), encode_value(each.value)) for each in carried.carried_facts(carried.Declared(), agent_kind)]


@dataclass(frozen=True)
class _Grant:
    node: Id
    operation: Operation


def _grants(wall: Id, transaction: Id) -> list[_Grant]:
    return [_Grant(begun_node_id(wall, transaction, position), operation) for position, operation in enumerate(_GRANTED)]


def _creation_hash(creation: CreationInput) -> bytes:
    wall = creation.place.organization
    agent = creation.place.agent
    nodes = _grants(wall, creation.transaction)
    fields: list[Field] = [f_text(COMMAND_TAG), f_count(0), f_absent(), f_count(0)]
    fields += [f_id(creation.transaction), f_text(creation.reason), f_count(0)]
    # The one start: the first agent, closed on both sides, under the Agent kind at version 1, unmodded, stating no fact.
    fields += [f_count(1), f_id(agent), f_int(2), f_int(2), f_text(AGENT_KIND), f_int(AGENT_KIND_VERSION), f_absent(), f_absent(), f_count(0)]
    fields += [f_count(0), f_count(1), f_int(1), *declaration_fields(state_declaration()), f_count(0), f_count(0)]
    facts = _carried_facts(wall)
    fields.append(f_count(len(facts)))
    for fact in facts:
        fields += [f_id(fact.attribute), f_int(fact.type_number), f_bytes(fact.content)]
    fields += [f_count(0), f_count(0), f_count(len(nodes))]
    for each in nodes:
        fields += [f_id(each.node), f_count(0), f_count(1), f_int(1), f_id(agent), f_int(int(each.operation))]
    ordered = sorted(nodes, key=lambda grant: grant.node)
    fields.append(f_count(len(ordered)))
    for each in ordered:
        fields += [f_id(each.node), f_bytes(OPEN_SCOPE)]
    # What the act is to its wall: it founds it (case 2), no automation agent; no call; no reads; the transaction under the generic kind.
    fields += [f_int(2), f_absent(), f_absent(), f_count(0), f_absent()]
    return leaf(Domain.COMMAND, fields)


def creation_bytes(creation: CreationInput) -> bytes:
    """The creation command's stored bytes (`Command::encode`), signed by `creation.signer` under the action of the operation Create."""
    agent = creation.place.agent
    wall = creation.place.organization
    received = creation.signer.prove_command_under(creation.claim, _creation_hash(creation), action_of(Operation.CREATE))
    put = Put()
    put.number(1)
    put_received(put, received)
    # The trigger's facts: none; the trigger under the generic kind (case 1); the node's facts: none.
    put.count(0).number(1).count(0)
    put.id(creation.transaction).text(creation.reason).count(0)
    # The one start, then no change.
    put.count(1).id(agent).number(2).number(2).text(AGENT_KIND).number(AGENT_KIND_VERSION).number(1).count(0).id(STATE_ATTRIBUTE)
    put.count(0)
    put.count(1).number(1)
    put_declaration(put, state_declaration())
    put.count(0).count(0)
    facts = _carried_facts(wall)
    put.count(len(facts))
    for fact in facts:
        put.id(fact.attribute).number(fact.type_number).bytes(fact.content)
    put.count(0).count(0)
    nodes = _grants(wall, creation.transaction)
    put.count(len(nodes))
    for position, each in enumerate(nodes):
        # The node: its wall, transaction and position, its first member the agent (a record, atom 1), no fact, its kind; then its grant.
        put.id(wall).id(creation.transaction).count(position).count(1).number(1).id(agent).count(0).text(GRANT_KIND).number(GRANT_KIND_VERSION)
        put.number(2).number(int(each.operation)).bytes(OPEN_SCOPE)
    # What the act is to its wall: it founds it (case 2); no call (generic, case 1); no reads; the transaction under the generic kind.
    put.number(2).number(1).count(0).number(1)
    return put.done()


def creation_body(creation: CreationInput, environment: Environment) -> CreationBody:
    """The body of `POST /v1/walls/{wall}/founding`: the creation command, its key's public half and the environment the wall was issued
    in, so a front that paused or restarted after the issue still founds it."""
    place = creation.place
    return {
        "command": to_base64(creation_bytes(creation)),
        "environment": environment,
        "key": {"origin": place.origin, "id": place.key_id, "agent": place.agent, "public": to_base64(creation.signer.key.public_bytes)},
    }
