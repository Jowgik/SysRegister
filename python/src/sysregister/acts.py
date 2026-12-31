"""An act of several parts, written by a typed builder (design.md 4.2: "One operation at any level is one act"; crates/engine/src/body.rs).

    db.acts().starting().add("Note", {"status": "draft"}).add("Note", {"status": "draft"}).send()
    db.acts().changing().add(note, {"status": "published"}, expect=2).add(other, {"status": "published"}).send()
    db.acts().retracting().add(note, {"price": amount(500)}).send()
    db.acts().joining().add(vehicle, node).add(buyer, node).send()
    db.acts().leaving().add(vehicle, node).send()
    db.acts().transferring().add(Move("KRW", 1000, source, alice)).add(Move("KRW", 300, alice, bob)).send()

Every part of one builder is one operation, so the whole is one act, applied whole or refused whole with the engine's code. The engine
also allows one act of a mixed set of unit primitives across units, where the grant gate needs the grant of every operation called; a
body may name several operations and the SDK signs the action of that set. The client states no rule the engine decides: a part that
breaks a rule is the engine's refusal of the act, with every part unwritten.

A change names with `expect` the version of the unit it read; the engine refuses the act JG1390 when the unit has moved past it, writing
nothing (design.md section 2: "an act names what it reads and writes").

What a builder holds and the body it writes are in its `Parts` class, once; the blocking builder and the async one of each differ only
in how they send it.
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from dataclasses import dataclass, replace
from typing import Generic, Protocol, Self, TypeVar

from .base import SregError
from .body import Written, empty_body, print_body
from .client import Applied
from .command import Operation
from .definitions import Defined
from .ids import Id
from .moves import Move
from .named import FactInput, change_part, read_part, start_part


class ActEmpty(SregError):
    """A builder with no part: an act that does nothing is no act."""

    def __init__(self, what: str) -> None:
        super().__init__(f"an act of {what} names no part: add at least one")
        self.what = what


class StartedUnitsMissing(SregError):
    """The act that started units was applied and the kind's units do not hold as many started by its transaction as the act asked."""

    def __init__(self, kind: str, transaction: Id, asked: int, found: int) -> None:
        super().__init__(f"the act {transaction} was applied and started {found} units of {kind} where {asked} were asked")
        self.kind = kind
        self.transaction = transaction


@dataclass(frozen=True)
class StartedUnits:
    """The units one act started, in the order the parts asked, and the act that started them."""

    transaction: Id
    time: int
    units: tuple[Id, ...]
    first: bool | None = None
    """True when this is the first answer to the act's ask, false for a replay; None from a front of an older contract, which names no marker."""


class DefinitionsHost(Protocol):
    """What the parts of an act ask of either client: the definitions it types values by."""

    def definitions(self) -> Defined | None: ...


class ActHost(DefinitionsHost, Protocol):
    """What the blocking builders ask of the developer's client."""

    def write_written(self, written: Written, idempotency_key: str | None = None) -> Applied: ...

    def send_moves(self, reason: str, moves: Sequence[Move], idempotency_key: str | None = None) -> Applied: ...


class AsyncActHost(DefinitionsHost, Protocol):
    """What the async builders ask of the developer's calls."""

    async def write_written(self, written: Written, idempotency_key: str | None = None) -> Applied: ...

    async def send_moves(self, reason: str, moves: Sequence[Move], idempotency_key: str | None = None) -> Applied: ...


H = TypeVar("H", bound=DefinitionsHost)


@dataclass(frozen=True)
class StartParts(Generic[H]):
    """The units an act starts, each of a kind with its facts by name."""

    host: H
    parts: tuple[tuple[str, Mapping[str, FactInput]], ...] = ()

    def add(self, kind: str, facts: Mapping[str, FactInput]) -> Self:
        """The act with one more unit of `kind` started stating `facts`."""
        return replace(self, parts=(*self.parts, (kind, facts)))

    def written(self, reason: str | None) -> Written:
        """The act's body."""
        if not self.parts:
            raise ActEmpty("starts")
        body = empty_body(f"starts {len(self.parts)} units" if reason is None else reason)
        body["starts"] = [start_part(kind, facts, self.host.definitions()) for kind, facts in self.parts]
        return Written(print_body(body), Operation.START)

    def started(self, applied: Applied) -> StartedUnits:
        """The started unit ids the act's answer names, in the order the parts asked."""
        if len(applied.started) != len(self.parts):
            kind = ", ".join(dict.fromkeys(each for each, _ in self.parts))
            raise StartedUnitsMissing(kind, applied.transaction, len(self.parts), len(applied.started))
        return StartedUnits(applied.transaction, applied.time, applied.started, applied.first)


@dataclass(frozen=True)
class ChangeParts(Generic[H]):
    """The facts an act states of existing units, each change with the version of the unit it read when it names one."""

    host: H
    parts: tuple[tuple[Id, Mapping[str, FactInput], int | None], ...] = ()

    def add(self, unit: Id, facts: Mapping[str, FactInput], expect: int | None = None) -> Self:
        """The act with one more unit stating `facts`; `expect` is the version of the unit the caller read."""
        return replace(self, parts=(*self.parts, (unit, facts, expect)))

    def written(self, reason: str | None) -> Written:
        """The act's body."""
        if not self.parts:
            raise ActEmpty("changes")
        body = empty_body(f"changes {len(self.parts)} units" if reason is None else reason)
        defined = self.host.definitions()
        body["changes"] = [change_part(unit, facts, defined) for unit, facts, _ in self.parts]
        body["reads"] = [read_part(unit, expect) for unit, _, expect in self.parts if expect is not None]
        return Written(print_body(body), Operation.STATE)


@dataclass(frozen=True)
class RetractParts(Generic[H]):
    """The facts an act takes back: each names the value it takes back, and takes back the value the unit holds only when they are equal."""

    host: H
    parts: tuple[tuple[Id, Mapping[str, FactInput]], ...] = ()

    def add(self, unit: Id, facts: Mapping[str, FactInput]) -> Self:
        """The act with one more unit taking back `facts`, each by name with the value taken back."""
        return replace(self, parts=(*self.parts, (unit, facts)))

    def written(self, reason: str | None) -> Written:
        """The act's body."""
        if not self.parts:
            raise ActEmpty("retracts")
        body = empty_body(f"takes back facts of {len(self.parts)} units" if reason is None else reason)
        defined = self.host.definitions()
        body["changes"] = [change_part(unit, facts, defined, "retract") for unit, facts in self.parts]
        return Written(print_body(body), Operation.RETRACT)


def _link(member: Id, node: Id) -> dict[str, object]:
    return {"member": {"unit": member}, "node": node}


@dataclass(frozen=True)
class JoinParts(Generic[H]):
    """The units an act joins to nodes."""

    host: H
    parts: tuple[tuple[Id, Id], ...] = ()

    def add(self, member: Id, node: Id) -> Self:
        """The act with `member` also joining `node`."""
        return replace(self, parts=(*self.parts, (member, node)))

    def written(self, reason: str | None) -> Written:
        """The act's body."""
        if not self.parts:
            raise ActEmpty("joins")
        body = empty_body(f"joins {len(self.parts)} members" if reason is None else reason)
        body["joins"] = [_link(member, node) for member, node in self.parts]
        return Written(print_body(body), Operation.JOIN)


@dataclass(frozen=True)
class LeaveParts(Generic[H]):
    """The units an act takes out of nodes."""

    host: H
    parts: tuple[tuple[Id, Id], ...] = ()

    def add(self, member: Id, node: Id) -> Self:
        """The act with `member` also leaving `node`."""
        return replace(self, parts=(*self.parts, (member, node)))

    def written(self, reason: str | None) -> Written:
        """The act's body."""
        if not self.parts:
            raise ActEmpty("leaves")
        body = empty_body(f"takes {len(self.parts)} members out" if reason is None else reason)
        body["leaves"] = [_link(member, node) for member, node in self.parts]
        return Written(print_body(body), Operation.LEAVE)


@dataclass(frozen=True)
class TransferParts(Generic[H]):
    """The value an act moves, each move an amount in a currency from one account to another."""

    host: H
    parts: tuple[Move, ...] = ()

    def add(self, move: Move) -> Self:
        """The act with one more move."""
        return replace(self, parts=(*self.parts, move))

    def said(self, reason: str | None) -> str:
        """The act's reason."""
        if not self.parts:
            raise ActEmpty("transfers")
        return f"moves value in {len(self.parts)} move{'' if len(self.parts) == 1 else 's'}" if reason is None else reason


class StartAct(StartParts[ActHost]):
    """An act that starts units, each of a kind with its facts by name."""

    def send(self, reason: str | None = None, idempotency_key: str | None = None) -> StartedUnits:
        """Sends the act; its started unit ids come from the act's answer, in the order the parts asked, with no unit list read."""
        return self.started(self.host.write_written(self.written(reason), idempotency_key))


class ChangeAct(ChangeParts[ActHost]):
    """An act that states facts of existing units, each change with the version of the unit it read when it names one."""

    def send(self, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        """Sends the act: every change applied, or the engine's refusal of the whole."""
        return self.host.write_written(self.written(reason), idempotency_key)


class RetractAct(RetractParts[ActHost]):
    """An act that takes facts back: each names the value it takes back, and takes back the value the unit holds only when they are equal."""

    def send(self, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        """Sends the act: every fact taken back, or the engine's refusal of the whole."""
        return self.host.write_written(self.written(reason), idempotency_key)


class JoinAct(JoinParts[ActHost]):
    """An act that joins units to nodes."""

    def send(self, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        """Sends the act: every join applied, or the engine's refusal of the whole."""
        return self.host.write_written(self.written(reason), idempotency_key)


class LeaveAct(LeaveParts[ActHost]):
    """An act that takes units out of nodes."""

    def send(self, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        """Sends the act: every leave applied, or the engine's refusal of the whole."""
        return self.host.write_written(self.written(reason), idempotency_key)


class TransferAct(TransferParts[ActHost]):
    """An act that moves value, each move an amount in a currency from one account to another."""

    def send(self, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        """Sends the act as a signed command (a body cannot carry a move, JG414): every move applied, or the engine's refusal of the whole."""
        return self.host.send_moves(self.said(reason), self.parts, idempotency_key)


class Acts:
    """The builders of an environment's acts: one method for each operation an act may hold."""

    def __init__(self, host: ActHost) -> None:
        self._host = host

    def starting(self) -> StartAct:
        return StartAct(self._host)

    def changing(self) -> ChangeAct:
        return ChangeAct(self._host)

    def retracting(self) -> RetractAct:
        return RetractAct(self._host)

    def joining(self) -> JoinAct:
        return JoinAct(self._host)

    def leaving(self) -> LeaveAct:
        return LeaveAct(self._host)

    def transferring(self) -> TransferAct:
        return TransferAct(self._host)


class AsyncStartAct(StartParts[AsyncActHost]):
    """`StartAct`, its send awaited."""

    async def send(self, reason: str | None = None, idempotency_key: str | None = None) -> StartedUnits:
        return self.started(await self.host.write_written(self.written(reason), idempotency_key))


class AsyncChangeAct(ChangeParts[AsyncActHost]):
    """`ChangeAct`, its send awaited."""

    async def send(self, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        return await self.host.write_written(self.written(reason), idempotency_key)


class AsyncRetractAct(RetractParts[AsyncActHost]):
    """`RetractAct`, its send awaited."""

    async def send(self, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        return await self.host.write_written(self.written(reason), idempotency_key)


class AsyncJoinAct(JoinParts[AsyncActHost]):
    """`JoinAct`, its send awaited."""

    async def send(self, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        return await self.host.write_written(self.written(reason), idempotency_key)


class AsyncLeaveAct(LeaveParts[AsyncActHost]):
    """`LeaveAct`, its send awaited."""

    async def send(self, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        return await self.host.write_written(self.written(reason), idempotency_key)


class AsyncTransferAct(TransferParts[AsyncActHost]):
    """`TransferAct`, its send awaited."""

    async def send(self, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        return await self.host.send_moves(self.said(reason), self.parts, idempotency_key)


class AsyncActs:
    """`Acts`, each builder's send awaited."""

    def __init__(self, host: AsyncActHost) -> None:
        self._host = host

    def starting(self) -> AsyncStartAct:
        return AsyncStartAct(self._host)

    def changing(self) -> AsyncChangeAct:
        return AsyncChangeAct(self._host)

    def retracting(self) -> AsyncRetractAct:
        return AsyncRetractAct(self._host)

    def joining(self) -> AsyncJoinAct:
        return AsyncJoinAct(self._host)

    def leaving(self) -> AsyncLeaveAct:
        return AsyncLeaveAct(self._host)

    def transferring(self) -> AsyncTransferAct:
        return AsyncTransferAct(self._host)
