"""The query of a wall's operations routes and the text of their bodies (contract 16; crates/serve/src/ops.rs).

The bodies' types are in `bodies` and the answers of these routes, the acts list among them, in `answers`, both made from the contract;
the answers are named here as before.
"""

from __future__ import annotations

import json
from collections.abc import Mapping
from dataclasses import dataclass

from ._sizes import HASH_BYTES as HEAD_BYTES
from .answers import (
    ActRow as ActRow,
    ActsList as ActsList,
    Delivery as Delivery,
    ExportMade as ExportMade,
    ExportTable as ExportTable,
    ReadinessCheck as ReadinessCheck,
    ReadinessRun as ReadinessRun,
    ReadinessRuns as ReadinessRuns,
    Verified as Verified,
    Webhook as Webhook,
    Webhooks as Webhooks,
    acts_list_of as acts_list_of,
    export_made_of as export_made_of,
    readiness_run_of as readiness_run_of,
    readiness_runs_of as readiness_runs_of,
    verified_of as verified_of,
    webhook_of as webhook_of,
    webhooks_of as webhooks_of,
)
from .bodies import VerifySubject as VerifySubject
from .ids import Id
from .wire import query_value

__all__ = [
    "HEAD_BYTES",
    "NO_FILTER",
    "ActRow",
    "ActsFilter",
    "ActsList",
    "Delivery",
    "ExportMade",
    "ExportTable",
    "ReadinessCheck",
    "ReadinessRun",
    "ReadinessRuns",
    "Verified",
    "VerifySubject",
    "Webhook",
    "Webhooks",
    "acts_list_of",
    "acts_query",
    "body_text",
    "export_made_of",
    "page_query",
    "query_of",
    "readiness_run_of",
    "readiness_runs_of",
    "target_of",
    "verified_of",
    "webhook_of",
    "webhooks_of",
]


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


def body_text(value: Mapping[str, object]) -> str:
    """A POST body's exact text, written without spaces as the TypeScript SDK's `JSON.stringify` writes it, so the hash its proof signs
    is over the same bytes in both SDKs."""
    return json.dumps(value, separators=(",", ":"))


def acts_query(acts_filter: ActsFilter) -> str | None:
    """The query text of `acts_filter`, each set filter as `name=value` with its value percent-encoded (`query_value`), in the order
    agent, code, from (`since`), to (`until`); None when no filter is set, so the target carries no `?`."""
    return query_of(("agent", acts_filter.agent), ("code", acts_filter.code), ("from", acts_filter.since), ("to", acts_filter.until))


def query_of(*pairs: tuple[str, str | None]) -> str | None:
    """The query text of `pairs`, each one set as `name=value` with its value percent-encoded (`query_value`), in the order given; None
    when none is set."""
    said = [f"{name}={query_value(value)}" for name, value in pairs if value is not None]
    return "&".join(said) if said else None


def page_query(limit: int | None, after: str | None) -> str | None:
    """The query of one page of a list (crates/serve/src/page_asked.rs `PageAsked::parse`): how many entries it holds and the `next` the
    page before gave. The front holds a limit left out to its most, and refuses one outside 1 to 100."""
    return query_of(("limit", None if limit is None else str(limit)), ("after", after))


def target_of(path: str, query: str | None) -> str:
    """The target of a request: `path` alone, or with `query` after its `?`."""
    return path if query is None else f"{path}?{query}"
