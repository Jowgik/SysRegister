"""Grants after founding, a second agent, a grant revoke and an agent key rotation, as signed commands (ADR 0009; ADR 0005).

crates/engine/src/command.rs `Command::creating_grant`, `Command::starting`, `Command::beginning_key`, `Command::ending_key`,
`Command::leaving`, and crates/node/src/link.rs `Beginning::by`. The engine's rule that one act calls one operation stands: a start
and a key begin, or a key end and a key begin, are two acts, each signed by the acting key.
"""

from __future__ import annotations

from collections.abc import Callable, Coroutine, Sequence
from dataclasses import dataclass

from ._transport import blocking, lifted
from ._words import AGENT_KIND_VERSION
from .base import SregError
from .claim import Signer
from .client import Applied
from .command import (
    Atom,
    AtomMember,
    Beginning,
    Content,
    GrantNode,
    KeyBegun,
    KeyEnded,
    KindVersion,
    LinkStep,
    Links,
    Operation,
    Start,
    Sides,
    empty_content_at,
)
from .creation import AGENT_KIND, GRANT_KIND, GRANT_KIND_VERSION, STATE_ATTRIBUTE
from .fact import FactAsk, TextValue
from .ids import Id, issue_id
from .key import OriginKey
from .node_id import begun_node_id
from .scope import OPEN, Scope, scope_bytes


class GrantWithoutHolder(SregError):
    """A grant asks for at least its first holder (`NewGrant::new`)."""

    def __init__(self) -> None:
        super().__init__("a grant names no holder: give at least one agent unit id")


@dataclass(frozen=True)
class Granted:
    """A grant made: its act's transaction and time, and the grant node id the act began."""

    transaction: Id
    time: int
    node: Id


@dataclass(frozen=True)
class KeyPlacement:
    """The public side of a key begun for an agent: its origin, its key id, its agent and its 32 public bytes."""

    origin: Id
    id: Id
    agent: Id
    public_bytes: bytes


@dataclass(frozen=True)
class AgentKey:
    """A new key made for an agent: its placement, its 32 secret bytes and its 32 public bytes."""

    origin: Id
    id: Id
    agent: Id
    secret: bytes
    public_bytes: bytes


@dataclass(frozen=True)
class StartedAgent:
    """A second agent started: the start act, its Agent unit, and the key begun for it (its key act's transaction and time)."""

    transaction: Id
    time: int
    unit: Id
    key: AgentKey
    key_transaction: Id
    key_time: int


@dataclass(frozen=True)
class RotatedKey:
    """An agent's key rotated: the begin act of the new key, the ended key id and the end act's transaction and time."""

    transaction: Id
    time: int
    ended: Id
    key: AgentKey
    ended_transaction: Id
    ended_time: int


def grant_content(wall: Id, transaction: Id, reason: str, operation: Operation, holders: Sequence[Id], scope: Scope = OPEN) -> tuple[Content, Id]:
    """The command that creates the grant of `operation` held by `holders` within `scope`: one grant node begun at position 0.

    A grant given with no scope named is open, as it was before a scope could be stated.
    """
    if not holders:
        raise GrantWithoutHolder()
    node = begun_node_id(wall, transaction, 0)
    members = tuple(AtomMember(Atom.RECORD, holder) for holder in holders)
    beginning = Beginning(wall, transaction, 0, members, (), KindVersion(GRANT_KIND, GRANT_KIND_VERSION))
    content = Content(
        transaction,
        reason,
        links=Links(begun=(beginning,)),
        grants=(GrantNode(node, operation, scope_bytes(scope)),),
    )
    return content, node


def agent_start_content(transaction: Id, reason: str, unit: Id) -> Content:
    """The command that starts an Agent unit, closed on both sides, under the Agent kind at version 1, stating active by the state attribute."""
    state = FactAsk(STATE_ATTRIBUTE, TextValue("active"), "assert")
    start = Start(unit, Sides(False, False), KindVersion(AGENT_KIND, AGENT_KIND_VERSION), STATE_ATTRIBUTE, (state,))
    base = empty_content_at(transaction, reason)
    return Content(base.transaction, base.reason, starts=(start,))


def agent_key_begin_content(transaction: Id, reason: str, key: KeyPlacement) -> Content:
    """The command that begins `key` for its agent (`Command::beginning_key`)."""
    base = empty_content_at(transaction, reason)
    return Content(base.transaction, base.reason, keyings=(KeyBegun(key.origin, key.id, key.agent, key.public_bytes),))


def agent_key_end_content(transaction: Id, reason: str, key: Id) -> Content:
    """The command that ends the key `key` (`Command::ending_key`)."""
    base = empty_content_at(transaction, reason)
    return Content(base.transaction, base.reason, keyings=(KeyEnded(key),))


def grant_revoke_content(transaction: Id, reason: str, agent: Id, grant_node: Id) -> Content:
    """The command that takes `agent` out of `grant_node` (`Command::leaving`): a revoke of the grant, a leave row."""
    base = empty_content_at(transaction, reason)
    step = LinkStep(AtomMember(Atom.RECORD, agent), grant_node, "leave")
    return Content(base.transaction, base.reason, links=Links(steps=(step,)))


def _new_agent_key(agent: Id) -> AgentKey:
    key = OriginKey.generate()
    return AgentKey(issue_id(), issue_id(), agent, key.export_secret(), key.public_bytes)


def _placement(key: AgentKey) -> KeyPlacement:
    """The public side of `key`: what the command that begins it takes, so the secret is never handed to a command's maker."""
    return KeyPlacement(key.origin, key.id, key.agent, key.public_bytes)


SignerAsked = Callable[[], Coroutine[object, None, Signer]]
"""Where the acting agent signs, asked of the developer's calls."""

ContentSent = Callable[[Signer, Content, str | None], Coroutine[object, None, Applied]]
"""One act signed and sent by the developer's calls."""


class GrantCalls:
    """Grants on the acting agent's wall: create a grant and revoke one by leaving its holder, for the blocking client and the async one alike."""

    def __init__(self, signer: SignerAsked, send: ContentSent) -> None:
        self._signer = signer
        self._send = send

    async def create(self, operation: Operation, holders: Sequence[Id], reason: str | None = None, idempotency_key: str | None = None, scope: Scope = OPEN) -> Granted:
        """Creates one grant of `operation`, held by `holders` (the first and the others), signed as one Grant command; returns its act and grant node id.

        `scope` limits it: `within(...)` holds every act under the grant to each clause given, and with no scope named the grant is open.
        A read grant opens the attributes its `FieldsClause`s name, on the units its holder owns or holds authority over; within clauses
        that name no fields it opens nothing.
        """
        signer = await self._signer()
        said = f"grants {operation.name}" if reason is None else reason
        content, node = grant_content(signer.place.organization, issue_id(), said, operation, holders, scope)
        applied = await self._send(signer, content, idempotency_key)
        return Granted(applied.transaction, applied.time, node)

    async def revoke(self, agent: Id, grant_node: Id, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        """Revokes the grant `grant_node` from `agent`: one Leave command leaving the agent unit from the grant node."""
        signer = await self._signer()
        content = grant_revoke_content(issue_id(), "revokes a grant" if reason is None else reason, agent, grant_node)
        return await self._send(signer, content, idempotency_key)


class AgentCalls:
    """Agents on the acting agent's wall: start a second agent and rotate an agent's key, for the blocking client and the async one alike."""

    def __init__(self, signer: SignerAsked, send: ContentSent) -> None:
        self._signer = signer
        self._send = send

    async def start(self, reason: str | None = None, idempotency_key: str | None = None) -> StartedAgent:
        """Starts a second Agent unit with a new key: the Start act, then the BeginKey act for the new key, each signed by the acting agent."""
        signer = await self._signer()
        unit = issue_id()
        said = "starts an agent" if reason is None else reason
        started = await self._send(signer, agent_start_content(issue_id(), said, unit), idempotency_key)
        key = _new_agent_key(unit)
        keyed = await self._send(signer, agent_key_begin_content(issue_id(), "begins the agent's key", _placement(key)), None)
        return StartedAgent(started.transaction, started.time, unit, key, keyed.transaction, keyed.time)

    async def rotate(self, agent: Id, ended: Id, reason: str | None = None, idempotency_key: str | None = None) -> RotatedKey:
        """Rotates `agent`'s key `ended`: begins a new key naming the same agent and then ends the old key, each one act signed by the acting agent."""
        signer = await self._signer()
        key = _new_agent_key(agent)
        said = "rotates an agent's key" if reason is None else reason
        begun = await self._send(signer, agent_key_begin_content(issue_id(), said, _placement(key)), idempotency_key)
        ended_act = await self._send(signer, agent_key_end_content(issue_id(), said, ended), None)
        return RotatedKey(begun.transaction, begun.time, ended, key, ended_act.transaction, ended_act.time)


class Grants:
    """Each call of `GrantCalls`, run to its end on the calling thread."""

    def __init__(self, signer: Callable[[], Signer], send: Callable[[Signer, Content, str | None], Applied]) -> None:
        self._calls = GrantCalls(lifted(signer), lifted(send))

    create = blocking(GrantCalls.create)
    revoke = blocking(GrantCalls.revoke)


class Agents:
    """Each call of `AgentCalls`, run to its end on the calling thread."""

    def __init__(self, signer: Callable[[], Signer], send: Callable[[Signer, Content, str | None], Applied]) -> None:
        self._calls = AgentCalls(lifted(signer), lifted(send))

    start = blocking(AgentCalls.start)
    rotate = blocking(AgentCalls.rotate)
