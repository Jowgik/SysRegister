"""The async client, beside the blocking one (ADR 0005 section 5): the same calls, the same proofs, the same answers and refusals, awaited.

    from sysregister import aio

    db = aio.sreg(url="https://front.example", secret_key=os.environ["SREG_SECRET_KEY"])
    await db.deploy(definitions_text, "sandbox", "the first release")
    note = await db.kind("Note").start({"status": "draft"})
    one = await db.kind("Note").get(note.unit, ["status"])
    await db.close()

Each call is the one the blocking client runs (`FrontCalls`, `SregCalls` and the calls they hand out); only the transport differs, and
its waits give the event loop back. A client is used from one event loop, as the `httpx.AsyncClient` it sends with is.
"""

from ..acts import AsyncActs, AsyncChangeAct, AsyncJoinAct, AsyncLeaveAct, AsyncRetractAct, AsyncStartAct, AsyncTransferAct
from ..developer import KindCalls
from ..grants import AgentCalls, GrantCalls
from ..money import LedgerCalls
from ..nodes import NodeCalls
from ..platform import PlatformCalls
from ..sign_in import signing_in
from ..token_keys import TokenKeyCalls
from .developer import AsyncSreg, ledger, sreg
from .front import AsyncFront
from .portal import platform

__all__ = [
    "AgentCalls",
    "AsyncActs",
    "AsyncChangeAct",
    "AsyncFront",
    "AsyncJoinAct",
    "AsyncLeaveAct",
    "AsyncRetractAct",
    "AsyncSreg",
    "AsyncStartAct",
    "AsyncTransferAct",
    "GrantCalls",
    "KindCalls",
    "LedgerCalls",
    "NodeCalls",
    "PlatformCalls",
    "TokenKeyCalls",
    "ledger",
    "platform",
    "signing_in",
    "sreg",
]
