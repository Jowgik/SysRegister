"""An app user's sign-in through a token key (row 128; ADR 0005:71): the device makes its Ed25519 key, asks its identity
provider for an ID token whose nonce is base64url(SHA-256(the 32 public bytes)), posts both to the wall's sign-in route and
signs every later act with the device key. The secret never leaves the device.
"""

from __future__ import annotations

import hashlib
from dataclasses import dataclass

from ._transport import driven
from .client import Front, FrontCalls
from .claim import Signer
from .ids import Id
from .key import OriginKey, Place
from .octets import to_base64, to_base64url_unpadded


@dataclass(frozen=True)
class SignedIn:
    """An app user signed in: where the device key signs, the user's agent and the device key that signs the user's acts."""

    wall: Id
    agent: Id
    origin: Id
    key: Id
    device_key: OriginKey
    signer: Signer


def device_nonce(public_bytes: bytes) -> str:
    """The nonce an ID token must carry for the device key whose 32 public bytes are `public_bytes`: base64url(SHA-256(public_bytes)) without padding."""
    return to_base64url_unpadded(hashlib.sha256(public_bytes).digest())


def new_device_key() -> OriginKey:
    """A new device key for an app user's sign-in."""
    return OriginKey.generate()


def sign_in(front: Front, wall: Id, publishable: str, token: str, origin: str | None, key: OriginKey | None = None) -> SignedIn:
    """`signing_in` on the blocking client."""
    return driven(signing_in(front._calls, wall, publishable, token, origin, key))


async def signing_in(front: FrontCalls, wall: Id, publishable: str, token: str, origin: str | None, key: OriginKey | None = None) -> SignedIn:
    """Signs an app user in on the front `front` and wall `wall` with the token key `publishable`, the ID token `token` (its nonce device_nonce(key.public_bytes)) and the page's `origin`."""
    device = OriginKey.generate() if key is None else key
    answer = await front.sign_in(wall, {"publishable": publishable, "token": token, "public": to_base64(device.public_bytes)}, origin)
    signer = Signer(device, Place(answer.wall, answer.origin, answer.key, answer.agent))
    return SignedIn(answer.wall, answer.agent, answer.origin, answer.key, device, signer)
