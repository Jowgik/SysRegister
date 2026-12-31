"""The graph read (ADR 0019; `POST /v1/walls/{wall}/graph`): one query tree over a wall's units, nodes, members, versions and facts, read at one head.

    title = attribute_of(project, "title")
    read = db.graph({"by": "unit", "unit": item, "kind": "Item", "facts": [title], "hops": [
        {"hop": "nodes", "kind": "Order", "limit": 10, "hops": []},
    ]})

The contract shows the tree and its answer in words, as a tree of hops has no flat list of fields, so their types are written here from the
types the front parses and answers (crates/contract/src/graph/parsing.rs, answer.rs). A version, a fact and a unit at a time are the ones
`answers` reads, made from the contract. A query is sent as it is written.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal, NotRequired, TypedDict

from ._answer_reads import id_of, word_of
from .answers import UnitAt, UnitVersion, VersionFact, unit_at_of, unit_version_of, version_fact_of
from .errors import WireError
from .fields import Fields
from .ids import Id


class NodesHop(TypedDict):
    """Under a unit: a page of the nodes of the membership kind `kind` it stands in."""

    hop: Literal["nodes"]
    kind: str
    limit: int
    """how many rows the page holds, 1 to 200"""
    after: NotRequired[Id]
    """the `next` an earlier answer gave"""
    hops: list[NodeHop]


class VersionsHop(TypedDict):
    """Under a unit: a page of its versions, past the version numbered `after`."""

    hop: Literal["versions"]
    limit: int
    after: NotRequired[int]


class AsOfHop(TypedDict):
    """Under a unit: the unit as it stood at `at`, in microseconds."""

    hop: Literal["asOf"]
    at: int


class MembersHop(TypedDict):
    """Under a node: a page of the units of the kind `kind` that are its members."""

    hop: Literal["members"]
    kind: str
    limit: int
    after: NotRequired[Id]
    facts: list[Id]
    hops: list[UnitHop]


class InnerHop(TypedDict):
    """Under a node: a page of the nodes of the membership kind `kind` nested in it."""

    hop: Literal["inner"]
    kind: str
    limit: int
    after: NotRequired[Id]
    hops: list[NodeHop]


UnitHop = NodesHop | VersionsHop | AsOfHop
"""A hop under a unit."""

NodeHop = MembersHop | InnerHop
"""A hop under a node."""


class FromUnit(TypedDict):
    """The tree that starts at one unit; a fact is named by its attribute's id."""

    by: Literal["unit"]
    unit: Id
    kind: str
    facts: list[Id]
    hops: list[UnitHop]


class FromKind(TypedDict):
    """The tree that starts at a page of a kind's units."""

    by: Literal["kind"]
    kind: str
    limit: int
    after: NotRequired[Id]
    facts: list[Id]
    hops: list[UnitHop]


class FromNode(TypedDict):
    """The tree that starts at one node."""

    by: Literal["node"]
    node: Id
    kind: str
    hops: list[NodeHop]


GraphQuery = FromUnit | FromKind | FromNode
"""The query tree. The front refuses one of more than 8 hops on a path, 200 rows a hop or 2,000 rows in all with JG1636."""


@dataclass(frozen=True)
class GraphUnit:
    """A unit at its place in the tree, with the facts asked that the read grant opens and each hop's answer in the order asked."""

    unit: Id
    kind: str
    kind_version: int
    """the version of that kind the unit is pinned to"""
    facts: tuple[VersionFact, ...]
    hops: tuple[UnitRead, ...]


@dataclass(frozen=True)
class GraphNode:
    """A node at its place in the tree."""

    node: Id
    kind: str
    kind_version: int
    """the version of that kind the node is pinned to"""
    hops: tuple[NodeRead, ...]


@dataclass(frozen=True)
class NodesRead:
    """What a `nodes` hop read, and the cursor of the next page, None when no row is left."""

    nodes: tuple[GraphNode, ...]
    next: Id | None


@dataclass(frozen=True)
class VersionsRead:
    """What a `versions` hop read, and the number to send as `after` for the next page, None when no version is left."""

    versions: tuple[UnitVersion, ...]
    next: int | None


@dataclass(frozen=True)
class AsOfRead:
    """What an `asOf` hop read."""

    stood: UnitAt


@dataclass(frozen=True)
class MembersRead:
    """What a `members` hop read, and the cursor of the next page, None when no row is left."""

    members: tuple[GraphUnit, ...]
    next: Id | None


@dataclass(frozen=True)
class InnerRead:
    """What an `inner` hop read, and the cursor of the next page, None when no row is left."""

    nodes: tuple[GraphNode, ...]
    next: Id | None


UnitRead = NodesRead | VersionsRead | AsOfRead
"""What a hop under a unit read."""

NodeRead = MembersRead | InnerRead
"""What a hop under a node read."""


@dataclass(frozen=True)
class UnitsPage:
    """What a tree that starts at a kind read: a page of its units, and the cursor of the next, None when no unit is left."""

    units: tuple[GraphUnit, ...]
    next: Id | None


@dataclass(frozen=True)
class GraphAnswer:
    """The answer of a graph read, in the shape of its query."""

    root: GraphUnit | UnitsPage | GraphNode
    """the unit, the page of units or the node the tree starts at"""
    most_rows: int
    """the most rows the tree could answer"""


def _next_of(fields: Fields) -> Id | None:
    return None if fields.is_null("next") else id_of(fields, "next")


def _unit_read_of(fields: Fields) -> UnitRead:
    match word_of(fields, "hop", ("nodes", "versions", "asOf")):
        case "nodes":
            return NodesRead(tuple(_node_of(each) for each in fields.entries("nodes")), _next_of(fields))
        case "versions":
            return VersionsRead(tuple(unit_version_of(each) for each in fields.entries("versions")), None if fields.is_null("next") else fields.number("next"))
        case "asOf":
            return AsOfRead(unit_at_of(fields.object("stood")))
    raise WireError(fields.where, "the hop is none a unit holds")


def _node_read_of(fields: Fields) -> NodeRead:
    match word_of(fields, "hop", ("members", "inner")):
        case "members":
            return MembersRead(tuple(_unit_of(each) for each in fields.entries("members")), _next_of(fields))
        case "inner":
            return InnerRead(tuple(_node_of(each) for each in fields.entries("nodes")), _next_of(fields))
    raise WireError(fields.where, "the hop is none a node holds")


def _unit_of(fields: Fields) -> GraphUnit:
    return GraphUnit(
        id_of(fields, "unit"),
        fields.text("kind"),
        fields.number("kind_version"),
        tuple(version_fact_of(each) for each in fields.entries("facts")),
        tuple(_unit_read_of(each) for each in fields.entries("hops")),
    )


def _node_of(fields: Fields) -> GraphNode:
    return GraphNode(id_of(fields, "node"), fields.text("kind"), fields.number("kind_version"), tuple(_node_read_of(each) for each in fields.entries("hops")))


def _root_of(fields: Fields) -> GraphUnit | UnitsPage | GraphNode:
    match word_of(fields, "by", ("unit", "kind", "node")):
        case "unit":
            return _unit_of(fields.object("unit"))
        case "kind":
            return UnitsPage(tuple(_unit_of(each) for each in fields.entries("units")), _next_of(fields))
        case "node":
            return _node_of(fields.object("node"))
    raise WireError(fields.where, "the root is none a tree starts at")


def graph_answer_of(fields: Fields) -> GraphAnswer:
    """The answer of `POST /v1/walls/{wall}/graph`; a place of another shape is a `WireError` naming it."""
    return GraphAnswer(_root_of(fields.object("root")), fields.number("most_rows"))
