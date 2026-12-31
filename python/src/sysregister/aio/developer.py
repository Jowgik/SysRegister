"""The async client of a developer's environment and of its ledger: every call of `SregCalls` and `LedgerCalls`, awaited."""

from __future__ import annotations

import asyncio

import httpx

from ..answers import PlaceAnswer
from ..definitions import Defined
from ..developer import SregCalls, opened
from ..money import LedgerCalls
from ..secretkey import SecretKey
from .front import AsyncFront


class AsyncSreg(SregCalls):
    """The async client of a developer's environment."""

    def __init__(self, front: AsyncFront, secret: SecretKey, defined: Defined | None) -> None:
        super().__init__(front, secret, defined)
        self._placing = asyncio.Lock()

    async def place(self) -> PlaceAnswer:
        """Where the key signs, read from the front once, before the first signed call: calls that start together wait for the one read."""
        async with self._placing:
            return await super().place()


def sreg(url: str, secret_key: str | SecretKey, definitions: str | None = None, client: httpx.AsyncClient | None = None, cold_start_ms: float | None = None) -> AsyncSreg:
    """The async client of the front at `url`, made with what `sysregister.sreg` is made with, `client` an `httpx.AsyncClient`."""
    secret, defined = opened(secret_key, definitions)
    return AsyncSreg(AsyncFront(url, client, cold_start_ms), secret, defined)


def ledger(url: str, secret_key: str | SecretKey, definitions: str | None = None, client: httpx.AsyncClient | None = None) -> LedgerCalls:
    """The async ledger of the front at `url`, signing with `secret_key` (its text or the key read)."""
    return LedgerCalls(sreg(url, secret_key, definitions, client))
