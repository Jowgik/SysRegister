"""A wall's token keys on the developer's client (contract 22; crates/serve/src/app_users): through one, an app's users sign in.

    made = db.token_keys().add(TokenKeySettings(...))
    held = db.token_keys().list()
    db.token_keys().change_settings(made.publishable, TokenKeySettings(...))

Each call is a wall operation signed by the developer's secret key on the environment's wall. A product has no publishable key
(docs/design.md section 8): `publishable` here is the contract's name for a token key's id, the one a sign-in names.
"""

from __future__ import annotations

from collections.abc import Callable, Coroutine

from ._transport import blocking
from .answers import TokenIssuer as TokenIssuer, TokenKey as TokenKey, TokenKeys as TokenKeys, TokenKeySettings as TokenKeySettings, token_key_of, token_keys_of
from .claim import Signer
from .client import FrontCalls
from .ids import Id
from .ops import body_text
from .wire import OP_ADD_TOKEN_KEY, OP_TOKEN_KEY_SETTINGS, OP_TOKEN_KEYS


def settings_text(settings: TokenKeySettings) -> str:
    """The body that sends `settings`, its fields in the generated type's order; a settings with no token fact names none."""
    body: dict[str, object] = {
        "issuerFact": settings.issuer_fact,
        "issuers": [{"audience": each.audience, "discovery": each.discovery, "issuer": each.issuer} for each in settings.issuers],
        "kind": settings.kind,
        "moreRoles": list(settings.more_roles),
        "origins": list(settings.origins),
        "role": settings.role,
        "subjectFact": settings.subject_fact,
    }
    if settings.token_fact is not None:
        body["tokenFact"] = settings.token_fact
    return body_text(body)


class TokenKeyCalls:
    """The token keys of the acting agent's wall, for the blocking client (`TokenKeyClient`) and the async one alike."""

    def __init__(self, front: FrontCalls, signer: Callable[[], Coroutine[object, None, Signer]]) -> None:
        self._front = front
        self._signer = signer

    async def add(self, settings: TokenKeySettings) -> TokenKey:
        """`POST /v1/walls/{wall}/token-keys`: the wall's token key made with `settings`, its Ed25519 key made and held by the front."""
        signer = await self._signer()
        target = self._front.path_of(OP_ADD_TOKEN_KEY.route, {"wall": signer.place.organization})
        return token_key_of(await self._front._operation(OP_ADD_TOKEN_KEY, target, signer, settings_text(settings)))

    async def list(self) -> TokenKeys:
        """`GET /v1/walls/{wall}/token-keys`: the wall's token keys, each with its settings and whether it stands."""
        signer = await self._signer()
        target = self._front.path_of(OP_TOKEN_KEYS.route, {"wall": signer.place.organization})
        return token_keys_of(await self._front._operation(OP_TOKEN_KEYS, target, signer, None))

    async def change_settings(self, publishable: Id, settings: TokenKeySettings) -> TokenKey:
        """`POST /v1/walls/{wall}/token-keys/{publishable}/settings`: the settings of the token key `publishable` replaced whole by `settings`."""
        signer = await self._signer()
        target = self._front.path_of(OP_TOKEN_KEY_SETTINGS.route, {"wall": signer.place.organization, "publishable": publishable})
        return token_key_of(await self._front._operation(OP_TOKEN_KEY_SETTINGS, target, signer, settings_text(settings)))


class TokenKeyClient:
    """The token keys of the environment's wall: each call of `TokenKeyCalls`, run to its end on the calling thread."""

    def __init__(self, calls: TokenKeyCalls) -> None:
        self._calls = calls

    add = blocking(TokenKeyCalls.add)
    list = blocking(TokenKeyCalls.list)
    change_settings = blocking(TokenKeyCalls.change_settings)
