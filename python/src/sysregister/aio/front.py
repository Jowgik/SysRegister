"""The async client of the front's routes: every call of `FrontCalls`, awaited over an `httpx.AsyncClient`."""

from __future__ import annotations

import httpx

from .._transport import AwaitingTransport
from ..client import TIMEOUT_SECONDS, FrontCalls


class AsyncFront(FrontCalls):
    """An async client of the front at `base_url`, such as `http://127.0.0.1:8080`."""

    def __init__(self, base_url: str, client: httpx.AsyncClient | None = None, cold_start_ms: float | None = None) -> None:
        super().__init__(base_url, AwaitingTransport(client if client is not None else httpx.AsyncClient(timeout=TIMEOUT_SECONDS)), cold_start_ms)
