"""The async client of the platform's routes: every call of `PlatformCalls`, awaited."""

from __future__ import annotations

import httpx

from ..keyfile import KeyFile
from ..platform import PlatformCalls, portal_signer
from .front import AsyncFront


async def platform(url: str, portal_key: KeyFile, client: httpx.AsyncClient | None = None) -> PlatformCalls:
    """The platform of the front at `url`, signed by the portal's key; the platform's ids are asked of the front once."""
    front = AsyncFront(url, client)
    ids = await front.platform_ids()
    return PlatformCalls(front, portal_signer(portal_key, ids), ids)
