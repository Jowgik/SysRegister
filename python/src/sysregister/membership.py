"""The membership atom as a developer writes it (design.md section 3; founder, 2026-11-27: "yes. how would they connect otherwise?").

A unit holds no relation fact (founder-rulings.md:224), so a Sale names its Vehicle and its Buyer by being joined with them in a node of a
kind that names those member kinds in the definitions file. A membership holds no role (founder-rulings.md:141): who may join, leave or
begin a node is a grant on the operation, and the engine's own refusal says when a caller holds none. This module writes the bodies of a
node begun, a join and a leave, and reads a node's current members by the name of their kind. The front and the engine judge every one.
"""

from __future__ import annotations

from dataclasses import dataclass

from ._transport import driven
from .body import empty_body, print_body
from .claim import Signer
from .client import Applied, Front, FrontCalls
from .command import Operation
from .definitions import DefinitionsUnreadable
from .exactjson import parse_exact
from .ids import Id
from .names import attribute_of


@dataclass(frozen=True)
class NodeKind:
    """The kind a node is begun under: its name and the version the wall holds."""

    name: str
    version: int


def member_kinds_of(text: str, kind: str) -> list[str]:
    """The member kinds a kind of the definitions file names, in the file's order; a kind that is no membership names none."""
    file = parse_exact(text)
    if not isinstance(file, dict):
        raise DefinitionsUnreadable("file", "is not an object")
    kinds = file.get("kinds")
    if not isinstance(kinds, list):
        raise DefinitionsUnreadable("file.kinds", "is not a list")
    for each in kinds:
        if not isinstance(each, dict):
            raise DefinitionsUnreadable("kinds[]", "is not an object")
        if each.get("name") == kind:
            membership = each.get("membership")
            if membership is None:
                return []
            if not isinstance(membership, dict):
                raise DefinitionsUnreadable(f"kinds.{kind}.membership", "is not an object")
            named = membership.get("member_kinds")
            if named is None:
                return []
            if not isinstance(named, list):
                raise DefinitionsUnreadable(f"kinds.{kind}.membership.member_kinds", "is not a list")
            names: list[str] = []
            for one in named:
                if not isinstance(one, str):
                    raise DefinitionsUnreadable(f"kinds.{kind}.membership.member_kinds", "names a kind that is not text")
                names.append(one)
            return names
    raise DefinitionsUnreadable("file.kinds", f"holds no kind named {kind}")


def begin_node_body(project: Id, reason: str, kind: NodeKind, state_fact: str, state: str, first: Id, others: list[Id]) -> dict[str, object]:
    """A node begun: `first` joins it as it begins and `others` join with it, and it states `state_fact` (the kind's state fact) as `state`."""
    body = empty_body(reason)
    body["nodes_begun"] = [
        {
            "first": {"unit": first},
            "others": [{"unit": each} for each in others],
            "facts": [{"attribute": attribute_of(project, state_fact), "value": {"type": "text", "value": state}}],
            "kind": {"name": kind.name, "version": kind.version},
        }
    ]
    return body


def join_body(reason: str, member: Id, node: Id) -> dict[str, object]:
    """`member` joins `node`."""
    body = empty_body(reason)
    body["joins"] = [{"member": {"unit": member}, "node": node}]
    return body


def leave_body(reason: str, member: Id, node: Id) -> dict[str, object]:
    """`member` leaves `node`."""
    body = empty_body(reason)
    body["leaves"] = [{"member": {"unit": member}, "node": node}]
    return body


class MembershipCalls:
    """The calls of a node over the front's: a node begun, a join or a leave written, and a node's members read."""

    def __init__(self, front: FrontCalls) -> None:
        self._front = front

    async def begin_node(self, signer: Signer, body: dict[str, object], idempotency_key: str | None = None) -> Applied:
        """Begins a node: one act, the operation join."""
        return await self._front.act_text(signer, print_body(body), Operation.JOIN, idempotency_key)

    async def write_link(self, signer: Signer, body: dict[str, object], operation: Operation, idempotency_key: str | None = None) -> Applied:
        """A join or a leave: one act of `operation`, join or leave."""
        return await self._front.act_text(signer, print_body(body), operation, idempotency_key)

    async def current_members(self, signer: Signer, node: Id) -> list[Id]:
        """The units that are members of `node` now, from the node's rows (`GET /v1/walls/{wall}/nodes/{node}/members`)."""
        read = await self._front.node_members(signer, node)
        return [each.member for each in read.members if each.current]

    async def members_by_kind(self, signer: Signer, node: Id, kinds: list[str]) -> dict[str, list[Id]]:
        """The current members of `node` named by the kind of each: the kinds asked, each with its units that are in the node."""
        current = set(await self.current_members(signer, node))
        found: dict[str, list[Id]] = {}
        for kind in kinds:
            units = await self._front.units_of(signer, kind)
            found[kind] = [each.unit for each in units.units if each.unit in current]
        return found


def begin_node(front: Front, signer: Signer, body: dict[str, object], idempotency_key: str | None = None) -> Applied:
    """`MembershipCalls.begin_node` on the blocking client."""
    return driven(MembershipCalls(front._calls).begin_node(signer, body, idempotency_key))


def write_link(front: Front, signer: Signer, body: dict[str, object], operation: Operation, idempotency_key: str | None = None) -> Applied:
    """`MembershipCalls.write_link` on the blocking client."""
    return driven(MembershipCalls(front._calls).write_link(signer, body, operation, idempotency_key))


def current_members(front: Front, signer: Signer, node: Id) -> list[Id]:
    """`MembershipCalls.current_members` on the blocking client."""
    return driven(MembershipCalls(front._calls).current_members(signer, node))


def members_by_kind(front: Front, signer: Signer, node: Id, kinds: list[str]) -> dict[str, list[Id]]:
    """`MembershipCalls.members_by_kind` on the blocking client."""
    return driven(MembershipCalls(front._calls).members_by_kind(signer, node, kinds))
