"""The replay's answer and the sealer's public key (crates/serve/src/reading.rs, crates/sealer/src/publish.rs).

The contract shows no schema of the answer of `GET /v1/walls/{wall}/replay`, so its type and its reader are written here. The answers of
the other history reads, the outcome, the signed head, a unit's versions and a kind's declaring act, are in `answers`, made from the
contract, and are named here as before.
"""

from __future__ import annotations

from dataclasses import dataclass

import httpx
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

from . import _sizes
from ._answer_reads import id_of
from ._http import OK
from .answers import (
    BlockEntry as BlockEntry,
    KindDeclaring as KindDeclaring,
    LeafProof as LeafProof,
    SealedAction as SealedAction,
    SealedBlock as SealedBlock,
    SealedFact as SealedFact,
    SignedHead as SignedHead,
    TransactionOutcome as TransactionOutcome,
    UnitVersion as UnitVersion,
    UnitVersions as UnitVersions,
    VersionFact as VersionFact,
    kind_declaring_of as kind_declaring_of,
    signed_head_of as signed_head_of,
    transaction_outcome_of as outcome_of,
    unit_versions_of as unit_versions_of,
)
from .base import SregError
from .errors import SregTransportError, WireError
from .fields import Fields, Json
from .ids import Id

__all__ = [
    "HASH_BYTES",
    "SEALER_KEY_BYTES",
    "SIGNATURE_BYTES",
    "BlockEntry",
    "Finding",
    "KindDeclaring",
    "LeafProof",
    "Replay",
    "SealedAction",
    "SealedBlock",
    "SealedFact",
    "SealerKeyUnread",
    "SignedHead",
    "TransactionOutcome",
    "UnitVersion",
    "UnitVersions",
    "VersionFact",
    "kind_declaring_of",
    "outcome_of",
    "read_sealer_key",
    "replay_of",
    "sealer_key_name",
    "signed_head_of",
    "unit_versions_of",
]

HASH_BYTES = _sizes.HASH_BYTES
SIGNATURE_BYTES = _sizes.SIGNATURE_BYTES


@dataclass(frozen=True)
class Finding:
    """One difference a replay found between the stored record and the record run again."""

    act: Id
    sequence: int
    difference: Json


@dataclass(frozen=True)
class Replay:
    """`GET /v1/walls/{wall}/replay`: the wall run again, each difference named."""

    organization: Id
    acts: int
    findings: tuple[Finding, ...]


def replay_of(fields: Fields) -> Replay:
    """The replay answer: the wall, the acts run and each finding's act, sequence and difference."""
    return Replay(
        organization=id_of(fields, "wall"),
        acts=fields.number("acts"),
        findings=tuple(Finding(id_of(each, "act"), each.number("sequence"), each.object("difference").to_json()) for each in fields.entries("findings")),
    )


SEALER_KEY_BYTES = _sizes.KEY_BYTES
"""The bytes of the sealer's public key (RFC 8032)."""


class SealerKeyUnread(SregError):
    """The head store answered the read of a sealer's public key with another status than 200: no key is published under the name, or
    the store does not let it be read."""

    def __init__(self, key_name: str, status: int) -> None:
        super().__init__(f"the head store answered {status} to the read of {key_name}")
        self.key_name = key_name
        self.status = status


def sealer_key_name(wall: Id) -> str:
    """The key name the sealer's public key of `wall` is published under in the head store, beside its heads (crates/sealer/src/publish.rs
    `name`)."""
    return f"sealers/{wall}"


def read_sealer_key(client: httpx.Client, head_store: str, wall: Id) -> bytes:
    """The sealer's public key of `wall`, read with `client` from the head store at `head_store`, the address its objects are read at (the
    head store in the second account, outside the product's host; its operator gives the address). The key is the one the sealer wrote once
    under `sealer_key_name`, the key a head's signature is checked against. A failed connection is a `SregTransportError`; an answer other
    than 200 is a `SealerKeyUnread`; a body that is not 32 bytes of an Ed25519 key is a `WireError`."""
    name = sealer_key_name(wall)
    try:
        reply = client.get(f"{head_store}/{name}")
    except httpx.HTTPError as failure:
        raise SregTransportError("GET", name, failure) from failure
    if reply.status_code != OK:
        raise SealerKeyUnread(name, reply.status_code)
    key = reply.content
    if len(key) != SEALER_KEY_BYTES:
        raise WireError(f"GET {name}", f"the key is {len(key)} bytes, not {SEALER_KEY_BYTES}")
    try:
        Ed25519PublicKey.from_public_bytes(key)
    except ValueError as refused:
        raise WireError(f"GET {name}", "the key is not an Ed25519 public key") from refused
    return key
