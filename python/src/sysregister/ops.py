"""The answers of a wall's operations routes (contract 16; crates/serve/src/ops.rs).

The acts list, the webhook endpoints, the readiness runs, the export and the verify check, each read field by field as the front writes
it. A field the front writes another way is a `WireError`; nothing here is filled in for an absent field.
"""

from __future__ import annotations

import json
from dataclasses import dataclass
from typing import Literal

from . import _sizes
from .errors import WireError
from .fields import Fields
from .ids import Id, parse_id
from .octets import from_base64
from .wire import query_value

VerifySubject = Literal["record", "act"]
"""What `POST /v1/walls/{wall}/verify` checks (crates/serve/src/ops.rs `verify_add`)."""

HEAD_BYTES = _sizes.HASH_BYTES


@dataclass(frozen=True)
class ActsFilter:
    """The filters of `GET /v1/walls/{wall}/acts` (crates/serve/src/ops.rs `parse_query`): each one set narrows the list, None is a filter
    not set. A time is the front's UTC second, `YYYY-MM-DDTHH:MM:SSZ`; the front refuses another form with its own code."""

    agent: Id | None
    code: str | None
    since: str | None
    until: str | None


NO_FILTER = ActsFilter(agent=None, code=None, since=None, until=None)
"""Every act of the wall."""


def body_text(value: dict[str, object]) -> str:
    """A POST body's exact text, written without spaces as the TypeScript SDK's `JSON.stringify` writes it, so the hash its proof signs
    is over the same bytes in both SDKs."""
    return json.dumps(value, separators=(",", ":"))


def acts_query(acts_filter: ActsFilter) -> str | None:
    """The query text of `acts_filter`, each set filter as `name=value` with its value percent-encoded (`query_value`), in the order
    agent, code, from (`since`), to (`until`); None when no filter is set, so the target carries no `?`."""
    pairs: list[str] = []
    for name, value in (("agent", acts_filter.agent), ("code", acts_filter.code), ("from", acts_filter.since), ("to", acts_filter.until)):
        if value is not None:
            pairs.append(f"{name}={query_value(value)}")
    if not pairs:
        return None
    return "&".join(pairs)


@dataclass(frozen=True)
class ActRow:
    """One act of the list (`ActRowAnswer`): `code` is the refusal's code, None for an accepted act; `words` and `next` are empty for one."""

    id: Id
    at: str
    agent: Id
    outcome: Literal["accepted", "refused"]
    code: str | None
    words: str
    next: str


@dataclass(frozen=True)
class ActsList:
    """`GET /v1/walls/{wall}/acts` (`ActsAnswer`): the wall's acts in sealed order."""

    acts: tuple[ActRow, ...]


@dataclass(frozen=True)
class Delivery:
    """One delivery of a webhook endpoint (`DeliveryAnswer`): `http_status` is None when no endpoint answered."""

    at: str
    outcome: Literal["delivered", "failed"]
    http_status: int | None
    attempts: int


@dataclass(frozen=True)
class Webhook:
    """One webhook endpoint (`WebhookAnswer`)."""

    id: Id
    url: str
    signing_key_id: Id
    deliveries: tuple[Delivery, ...]


@dataclass(frozen=True)
class Webhooks:
    """`GET /v1/walls/{wall}/webhooks` (`WebhooksAnswer`)."""

    webhooks: tuple[Webhook, ...]


@dataclass(frozen=True)
class ReadinessCheck:
    """One readiness check (`CheckAnswer`): its number from 1 to 6."""

    number: int
    outcome: Literal["passed", "failed"]
    words: str


@dataclass(frozen=True)
class ReadinessRun:
    """One readiness run (`ReadinessRunAnswer`): `closed_at` is None while the run is open."""

    id: Id
    version: int
    opened_at: str
    closed_at: str | None
    checks: tuple[ReadinessCheck, ...]


@dataclass(frozen=True)
class ReadinessRuns:
    """`GET /v1/walls/{wall}/readiness-runs` (`ReadinessRunsAnswer`)."""

    runs: tuple[ReadinessRun, ...]


@dataclass(frozen=True)
class ExportTable:
    """One kind's table in an export (`ExportKindAnswer`)."""

    kind: str
    table: str
    history_table: str
    rows: int


@dataclass(frozen=True)
class ExportMade:
    """`POST /v1/walls/{wall}/exports` (`ExportAnswer`). The front of contract 17 refuses every export with JG1595 (no export design)."""

    id: Id
    made_at: str
    tables: tuple[ExportTable, ...]
    download: str


@dataclass(frozen=True)
class Verified:
    """`POST /v1/walls/{wall}/verify` (`VerifyAnswer`): `head_root` is the signed head's 32 bytes."""

    kind: VerifySubject
    id: Id
    head_sealed_at: str
    head_root: bytes
    holds: bool
    words: str


def _text_or_none(fields: Fields, name: str) -> str | None:
    if fields.is_null(name):
        return None
    return fields.text(name)


def _number_or_none(fields: Fields, name: str) -> int | None:
    if fields.is_null(name):
        return None
    return fields.number(name)


def _act_outcome(fields: Fields) -> Literal["accepted", "refused"]:
    said = fields.text("outcome")
    if said == "accepted":
        return "accepted"
    if said == "refused":
        return "refused"
    raise WireError(fields.where, f"outcome {said!r} is neither accepted nor refused")


def _delivery_outcome(fields: Fields) -> Literal["delivered", "failed"]:
    said = fields.text("outcome")
    if said == "delivered":
        return "delivered"
    if said == "failed":
        return "failed"
    raise WireError(fields.where, f"outcome {said!r} is neither delivered nor failed")


def _check_outcome(fields: Fields) -> Literal["passed", "failed"]:
    said = fields.text("outcome")
    if said == "passed":
        return "passed"
    if said == "failed":
        return "failed"
    raise WireError(fields.where, f"outcome {said!r} is neither passed nor failed")


def _subject(fields: Fields) -> VerifySubject:
    said = fields.text("kind")
    if said == "record":
        return "record"
    if said == "act":
        return "act"
    raise WireError(fields.where, f"kind {said!r} is neither record nor act")


def acts_list_of(fields: Fields) -> ActsList:
    return ActsList(
        acts=tuple(
            ActRow(
                id=parse_id(each.text("id")),
                at=each.text("at"),
                agent=parse_id(each.text("agent")),
                outcome=_act_outcome(each),
                code=_text_or_none(each, "code"),
                words=each.text("words"),
                next=each.text("next"),
            )
            for each in fields.entries("acts")
        )
    )


def webhook_of(fields: Fields) -> Webhook:
    return Webhook(
        id=parse_id(fields.text("id")),
        url=fields.text("url"),
        signing_key_id=parse_id(fields.text("signingKeyId")),
        deliveries=tuple(
            Delivery(at=each.text("at"), outcome=_delivery_outcome(each), http_status=_number_or_none(each, "httpStatus"), attempts=each.number("attempts"))
            for each in fields.entries("deliveries")
        ),
    )


def webhooks_of(fields: Fields) -> Webhooks:
    return Webhooks(webhooks=tuple(webhook_of(each) for each in fields.entries("webhooks")))


def readiness_run_of(fields: Fields) -> ReadinessRun:
    return ReadinessRun(
        id=parse_id(fields.text("id")),
        version=fields.number("version"),
        opened_at=fields.text("openedAt"),
        closed_at=_text_or_none(fields, "closedAt"),
        checks=tuple(ReadinessCheck(number=each.number("number"), outcome=_check_outcome(each), words=each.text("words")) for each in fields.entries("checks")),
    )


def readiness_runs_of(fields: Fields) -> ReadinessRuns:
    return ReadinessRuns(runs=tuple(readiness_run_of(each) for each in fields.entries("runs")))


def export_made_of(fields: Fields) -> ExportMade:
    return ExportMade(
        id=parse_id(fields.text("id")),
        made_at=fields.text("madeAt"),
        tables=tuple(
            ExportTable(kind=each.text("kind"), table=each.text("table"), history_table=each.text("historyTable"), rows=each.number("rows"))
            for each in fields.entries("tables")
        ),
        download=fields.text("download"),
    )


def verified_of(fields: Fields) -> Verified:
    head_root = from_base64(fields.text("headRoot"))
    if len(head_root) != HEAD_BYTES:
        raise WireError(fields.where, f"headRoot holds {len(head_root)} bytes, not the signed head's {HEAD_BYTES}")
    return Verified(
        kind=_subject(fields),
        id=parse_id(fields.text("id")),
        head_sealed_at=fields.text("headSealedAt"),
        head_root=head_root,
        holds=fields.boolean("holds"),
        words=fields.text("words"),
    )
