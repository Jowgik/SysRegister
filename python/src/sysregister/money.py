"""Money by currency name (crates/front/src/byname.rs, transaction_def.rs; ADR 0004, ADR 0005 section 5; design.md section 5).

An app moves value between accounts, each amount in a currency, and reads what an account holds::

    bank = sysregister.ledger(url, secret_key)
    bank.transfer([Move("KRW", 1000, source, alice)])
    bank.transfer([Move("KRW", 300, alice, bob), Move("USD", 50, source, bob)])
    won = bank.balance(alice, "KRW")

A currency is a measure: an account kind of the definitions file writes `"value": {"owe": false, "hold": true, "measures": ["KRW"]}`, and
the deploy declares each measure in the wall. A move lowers one account and raises another by one amount in one currency, so every currency
balances by construction (design.md section 5) and no balance is checked here; every refusal is the engine's, with the engine's code
(`SregRefusal`): JG312 and JG313 for a holding past what its kind's sides allow, JG1212 for a currency the account's kind does not
declare, JG1236 for an account whose kind declares no value, JG068 for a measure the wall does not declare, JG1558 for a currency name the
wall does not declare. Several moves in one act are applied whole or refused whole. The SDK states no rate, rounds nothing and exchanges
nothing (design-gates.md, gate 2): the caller states every amount.
"""

from __future__ import annotations

import json
from collections.abc import Sequence

import httpx

from ._transport import blocking
from .answers import Holding, Statement, holding_of, statement_of
from .bodies import NamedReadRequest
from .client import Applied
from .developer import Sreg, SregCalls, sreg
from .fields import Fields
from .ids import Id
from .measures import measure_of
from .moves import EntryEmpty, Move, MoveAmountUnwritable, entry_content
from .ops import query_of
from .secretkey import SecretKey
from .wire import NAMED_UNIT, OP_STATEMENT, looked_hash, proof_body


def holdings_of(fields: Fields) -> tuple[Holding, ...]:
    """The holdings of a unit's read: the answer's `holdings`, each balance an exact whole number."""
    return tuple(holding_of(each) for each in fields.entries("holdings"))


class LedgerCalls:
    """Every call of the ledger of a developer's environment, for the blocking client (`Ledger`) and the async one (`aio.ledger`) alike:
    moves of value by currency name, and what an account holds."""

    def __init__(self, db: SregCalls) -> None:
        self._db = db
        self._front = db._front

    async def transfer(self, moves: Sequence[Move], reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        """Moves `moves` in one act: every move is applied, or the engine refuses the act whole with the code of the first it refuses. With `idempotency_key`, the signed claim carries it as its custom key."""
        said = f"moves value in {len(moves)} move{'' if len(moves) == 1 else 's'}" if reason is None else reason
        return await self._db.send_moves(said, moves, idempotency_key)

    async def holdings(self, unit: Id) -> tuple[Holding, ...]:
        """What `unit` holds in each currency it has held value in, by the unit's read (`POST /v1/walls/{wall}/units/{unit}/named`)."""
        signer = await self._db._wall_signer()
        wall = signer.place.organization
        body: NamedReadRequest = {"project": (await self._db.place()).project.wall, "names": [], "proof": proof_body(signer.proof(looked_hash(unit, [])))}
        return holdings_of(await self._front._answered(NAMED_UNIT, self._front.path_of(NAMED_UNIT, {"wall": wall, "unit": unit}), {}, json.dumps(body)))

    async def balance(self, unit: Id, currency: str) -> int | None:
        """What `unit` holds in `currency`, or None when it never held value in it."""
        measure = measure_of((await self._db.place()).project.wall, currency)
        for each in await self.holdings(unit):
            if each.measure == measure:
                return each.balance
        return None

    async def statement(self, unit: Id, currency: str, since: str, until: str) -> Statement:
        """The lines of `unit`'s holding in `currency` from the UTC second `since` to `until`, both held, each with the act that moved it and
        the balance after it (`GET /v1/walls/{wall}/units/{unit}/statement`)."""
        measure = measure_of((await self._db.place()).project.wall, currency)
        query = query_of(("measure", measure), ("from", since), ("to", until))
        return statement_of(await self._db._operation(OP_STATEMENT, {"unit": unit}, query))

    async def close(self) -> None:
        """Closes the connections this client holds."""
        await self._db.close()


class Ledger:
    """The ledger of a developer's environment: each call of `LedgerCalls`, run to its end on the calling thread."""

    def __init__(self, db: Sreg) -> None:
        self._calls = LedgerCalls(db._calls)

    transfer = blocking(LedgerCalls.transfer)
    holdings = blocking(LedgerCalls.holdings)
    balance = blocking(LedgerCalls.balance)
    statement = blocking(LedgerCalls.statement)


def ledger(url: str, secret_key: str | SecretKey, definitions: str | None = None, client: httpx.Client | None = None) -> Ledger:
    """The ledger of the front at `url`, signing with `secret_key` (its text or the key read)."""
    return Ledger(sreg(url, secret_key, definitions, client))


__all__ = [
    "EntryEmpty",
    "Holding",
    "Ledger",
    "Move",
    "MoveAmountUnwritable",
    "entry_content",
    "holdings_of",
    "ledger",
]
