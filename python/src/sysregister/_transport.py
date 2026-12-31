"""The one thing the blocking and the async client differ in: how a request is sent and how a wait is waited (ADR 0005 section 5).

Every call of the SDK is written once, as a coroutine over a `Transport`: the request it builds, the proof it signs, the answer it reads
and the refusal it raises. The async client awaits that coroutine over `AwaitingTransport`; the blocking client runs the same coroutine
to its end over `BlockingTransport`, whose steps finish before they return, so it never suspends and needs no event loop.
"""

from __future__ import annotations

import asyncio
import time
from collections.abc import Callable, Coroutine
from functools import wraps
from types import FunctionType
from typing import Concatenate, ParamSpec, Protocol, TypeVar

import httpx

from .base import SregError

P = ParamSpec("P")
T = TypeVar("T")
C = TypeVar("C")
C_co = TypeVar("C_co", covariant=True)


class Transport(Protocol):
    """What a call asks of the world: one request answered, one wait waited, and the connections closed."""

    async def request(self, method: str, url: str, headers: dict[str, str], content: bytes | None) -> httpx.Response: ...

    async def wait(self, seconds: float) -> None: ...

    async def close(self) -> None: ...


class BlockingTransport:
    """The blocking client's transport: each step holds the calling thread until it is done."""

    def __init__(self, client: httpx.Client) -> None:
        self._client = client

    async def request(self, method: str, url: str, headers: dict[str, str], content: bytes | None) -> httpx.Response:
        return self._client.request(method, url, headers=headers, content=content)

    async def wait(self, seconds: float) -> None:
        time.sleep(seconds)

    async def close(self) -> None:
        self._client.close()


class AwaitingTransport:
    """The async client's transport: each step gives the event loop back until it is done."""

    def __init__(self, client: httpx.AsyncClient) -> None:
        self._client = client

    async def request(self, method: str, url: str, headers: dict[str, str], content: bytes | None) -> httpx.Response:
        return await self._client.request(method, url, headers=headers, content=content)

    async def wait(self, seconds: float) -> None:
        await asyncio.sleep(seconds)

    async def close(self) -> None:
        await self._client.aclose()


class CallSuspended(SregError):
    """A call of the blocking client gave control back before it ended: its transport is not a blocking one."""

    def __init__(self) -> None:
        super().__init__("a call of the blocking client suspended before it ended: its transport must be a BlockingTransport")


def driven(work: Coroutine[object, None, T]) -> T:
    """The answer of `work`, run to its end on the calling thread with no event loop."""
    try:
        work.send(None)
    except StopIteration as done:
        answer: T = done.value
        return answer
    work.close()
    raise CallSuspended()


class Held(Protocol[C_co]):
    """A blocking client: the face of the calls it holds."""

    @property
    def _calls(self) -> C_co: ...


def blocking(call: Callable[Concatenate[C, P], Coroutine[object, None, T]]) -> Callable[Concatenate[Held[C], P], T]:
    """The blocking client's method for `call`: the same parameters and the same answer, run to its end."""

    @wraps(call)
    def face(held: Held[C], /, *args: P.args, **kwargs: P.kwargs) -> T:
        return driven(call(held._calls, *args, **kwargs))

    return face


def worded(calls: type[object]) -> Callable[[type[C]], type[C]]:
    """Gives each method of a blocking client the words of the call it runs, so what a method says is written once."""

    def said(client: type[C]) -> type[C]:
        words = vars(calls)
        for name, held in vars(client).items():
            if isinstance(held, FunctionType) and held.__doc__ is None and name in words:
                held.__doc__ = words[name].__doc__
        return client

    return said


def lifted(call: Callable[P, T]) -> Callable[P, Coroutine[object, None, T]]:
    """A blocking function as the calls ask for one: a coroutine that never suspends."""

    async def answered(*args: P.args, **kwargs: P.kwargs) -> T:
        return call(*args, **kwargs)

    return answered
