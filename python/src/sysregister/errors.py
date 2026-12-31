"""Every refusal is one exception type carrying its JG code (ADR 0005 section 5).

The front answers a refusal as `{"code": ...}`, and an act the engine decided as `answers.ActAnswer`; nothing is raised as a string,
nothing is swallowed and no field an answer lacks is filled in.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import TYPE_CHECKING

from .base import SregError
from .ids import Id

if TYPE_CHECKING:
    from .answers import Suggestion


class WireError(SregError):
    """The front's answer is not shaped as its contract says: the field named is absent or of another type."""

    def __init__(self, where: str, why: str) -> None:
        super().__init__(f"{where}: {why}")
        self.where = where
        self.why = why


@dataclass(frozen=True)
class FrontRefused:
    """The front refused before the engine decided."""


@dataclass(frozen=True)
class Unproven:
    """The front could not prove the request's claim."""


@dataclass(frozen=True)
class EngineRefused:
    """The engine refused the act and recorded it."""

    transaction: Id
    time: int


@dataclass(frozen=True)
class Repeated:
    """The engine refused the act as a repeat of the transaction it refused first."""

    first: Id
    time: int


RefusalCase = FrontRefused | Unproven | EngineRefused | Repeated


@dataclass(frozen=True)
class RefusalHistory:
    """The typed attempt history of a repeated refusal, as the front answers it: how many attempts the history holds (the first
    refusal counted), the writer's time of the first refusal and of the latest attempt, and the agent that made the attempts.
    Each field is None when a front of an older contract does not name it."""

    count: int | None
    first_time: int | None
    last_time: int | None
    actor: Id | None


@dataclass(frozen=True)
class RefusalWords:
    """What a refusal says and what to do next, as the unit that owns its code writes them: the words a developer reads."""

    says: str
    next: str


@dataclass(frozen=True)
class NoCause:
    """The refusal wraps no cause."""


@dataclass(frozen=True)
class CauseRefused:
    code: str


@dataclass(frozen=True)
class CauseUnproven:
    code: str


@dataclass(frozen=True)
class CauseWriterStopped:
    code: str
    cause: RefusalCause


@dataclass(frozen=True)
class CauseRowsUnreadable:
    codes: tuple[str, ...]


RefusalCause = NoCause | CauseRefused | CauseUnproven | CauseWriterStopped | CauseRowsUnreadable


@dataclass(frozen=True)
class NoPlace:
    """The refusal is not of the definitions file."""


@dataclass(frozen=True)
class AtLine:
    """The line of the definitions text and the field the refusal names."""

    line: int
    field: str


DefinitionsPlace = NoPlace | AtLine


def checked_code(code: str, where: str) -> str:
    """A code is `JG` and digits."""
    digits = code[2:]
    if not code.startswith("JG") or not digits or not all(char in "0123456789" for char in digits):
        raise WireError(where, f"{code!r} is not a JG code")
    return code


def _words(code: str, status: int, came: RefusalCase) -> str:
    match came:
        case FrontRefused():
            return f"{code}: the front refused the request (HTTP {status})"
        case Unproven():
            return f"{code}: the front could not prove the request's claim (HTTP {status})"
        case EngineRefused(transaction, _):
            return f"{code}: the engine refused the act and recorded it as transaction {transaction} (HTTP {status})"
        case Repeated(first, _):
            return f"{code}: the engine refused the act as a repeat of transaction {first}, which it refused first (HTTP {status})"


class SregRefusal(SregError):
    """The front refused a request, with the engine's code and the HTTP status of the code's class."""

    def __init__(
        self,
        code: str,
        status: int,
        came: RefusalCase,
        words: RefusalWords | None = None,
        cause: RefusalCause = NoCause(),
        place: DefinitionsPlace = NoPlace(),
        units: tuple[Id, ...] | None = None,
        suggestions: tuple[Suggestion, ...] | None = None,
        first: bool | None = None,
        history: RefusalHistory | None = None,
    ) -> None:
        super().__init__(_words(code, status, came))
        self.code = code
        self.status = status
        self.came = came
        self.words = words
        self.cause = cause
        self.place = place
        self.units = units
        """The units and nodes a refused act names, those that break the version a refused move goes to; None when the answer names none of them."""
        self.suggestions = suggestions
        """What breaks each unit or node a refused act names, and the change that mends it; None when the answer names none of them."""
        self.first = first
        """True when this is the first answer to the act's ask, false for a replay or a repeated outcome; None when the answer names no marker."""
        self.history = history
        """The attempt history of a repeated refusal; None when the answer is not repeated or names none of its fields."""


class SregTransportError(SregError):
    """The request reached no contract answer: the connection failed, or a gateway or non-JSON HTTP answer arrived instead."""

    def __init__(self, method: str, target: str, failure: Exception, status: int | None = None) -> None:
        said = " (HTTP " + str(status) + ")" if status is not None else ""
        super().__init__(f"{method} {target} reached no answer{said}: {failure}")
        self.method = method
        self.target = target
        self.failure = failure
        self.status = status
        """The HTTP status of the gateway or non-JSON answer; None when no answer arrived at all."""
