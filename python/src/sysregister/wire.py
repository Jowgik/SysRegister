"""The wire form of every request this SDK makes (crates/front/src/wire.rs, route.rs): the paths, the hashes a proof signs, and the proof's body.

The routes are made from docs/contract.json (`routes.py`, sdk/python/scripts/routes.py) and held here under their names; the client
builds every path from them. The bodies' types are made from it too (`bodies.py`).
"""

from __future__ import annotations

from dataclasses import dataclass
from enum import IntEnum
from typing import Literal
from urllib.parse import quote

from .base import SregError
from .bodies import ProofBody, Target
from .claim import CustomKey, Received
from .ids import Id
from .leaf import Domain, f_bytes, f_id, f_int, f_text, leaf
from .octets import to_base64
from .routes import *  # every route, made from docs/contract.json, under the name callers import from here

CONTRACT_VERSION = 33
"""The version of the routes' contract this SDK is written against (crates/contract/src/lib.rs `CONTRACT_VERSION`): the SDK's one place for it."""


class ContractVersionMismatch(SregError):
    """The product's `GET /v1/contract` answers a version other than the one this SDK is written against (`CONTRACT_VERSION`)."""

    def __init__(self, held: int, served: int) -> None:
        super().__init__(f"the SDK is written against contract version {held} and the product serves contract version {served}")
        self.held = held
        self.served = served


def contract_version_held(served: int) -> int:
    """The version the product serves, when it is the one this SDK is written against; any other is a `ContractVersionMismatch`."""
    if served != CONTRACT_VERSION:
        raise ContractVersionMismatch(CONTRACT_VERSION, served)
    return served


PROOF_HEADER = "jowgik-proof"
"""The header a read or a platform request carries its proof in."""

PRODUCT_HEADER = "x-sreg-product"
"""The header a request of a product's path names its product in (contract 28): the id the path names; the front refuses another (JG1638)."""

UNDER_PRODUCT = "/v1/products/{product}/walls/{wall}/"
"""What a wall's path begins with in contract 28."""

UNDER_WALL = "/v1/walls/{wall}/"
"""What contract 27 began a wall's path with, which the front still serves (docs/contract.json `deprecated`)."""

KIND_QUERY = "kind"
"""The one query of the read of a kind's units: the kind's name."""

READ_TAG = "jowgik.front.read.1"

PLATFORM_TAG = "jowgik.front.platform.1"
"""The tag of the hash a portal signs for a platform request (`request_hash`)."""

ORGANIZATION_QUERY = "organization"
"""The one query of the products listing: the organization whose products are listed."""


class Asked(IntEnum):
    """What a signed read asks, each by its own number in the read's hash."""

    FACTS = 1
    OUTCOME = 2
    REPLAY = 3
    MEMBERS = 4
    VERSIONS = 5
    UNITS = 6
    KINDS = 7
    HEADS = 8
    DECLARING = 9
    DEPLOY = 10
    WRITTEN = 11
    LOOKED = 12
    PLACE = 13
    QUERY = 14
    USAGE = 15
    ACTS = 16
    WEBHOOKS = 17
    READINESS_RUNS = 18
    EXPORTS = 19
    VERIFY = 20
    TELEMETRY = 21
    UNIT_COUNTS = 22
    UNIT_NODES = 24
    GRANTS = 25
    KIND_VERSIONS = 26
    STATEMENT = 27
    AS_OF = 28
    DATED = 29
    AGENT_KEYS = 34
    TOKEN_KEYS = 35
    GRAPH = 36
    EFFECT_RESERVE = 37
    EFFECT_CONFIRM = 38
    EFFECT_RELEASE = 39
    EFFECT_RECONCILE = 40


OperationsAsked = Literal[
    Asked.ACTS,
    Asked.WEBHOOKS,
    Asked.READINESS_RUNS,
    Asked.EXPORTS,
    Asked.VERIFY,
    Asked.TELEMETRY,
    Asked.UNIT_COUNTS,
    Asked.UNIT_NODES,
    Asked.GRANTS,
    Asked.KIND_VERSIONS,
    Asked.STATEMENT,
    Asked.AS_OF,
    Asked.DATED,
    Asked.AGENT_KEYS,
    Asked.TOKEN_KEYS,
    Asked.GRAPH,
    Asked.EFFECT_RESERVE,
    Asked.EFFECT_CONFIRM,
    Asked.EFFECT_RELEASE,
    Asked.EFFECT_RECONCILE,
]
"""What a wall operation asks in its proof's hash (contract 16)."""


@dataclass(frozen=True)
class WallOperation:
    """A route of a wall's operations and what it asks in its proof's hash: the one pairing, as the front pairs each route with its
    `Asked` (crates/serve/src/lib.rs `Parsed::read`, each route's `ops::signed_received`)."""

    route: Route
    asked: OperationsAsked


OP_ACTS_OF = WallOperation(ACTS_OF, Asked.ACTS)
OP_WEBHOOKS = WallOperation(WEBHOOKS, Asked.WEBHOOKS)
OP_ADD_WEBHOOK = WallOperation(ADD_WEBHOOK, Asked.WEBHOOKS)
OP_READINESS_RUNS = WallOperation(READINESS_RUNS, Asked.READINESS_RUNS)
OP_ADD_READINESS_RUN = WallOperation(ADD_READINESS_RUN, Asked.READINESS_RUNS)
OP_EXPORTS = WallOperation(EXPORTS, Asked.EXPORTS)
OP_VERIFY = WallOperation(VERIFY, Asked.VERIFY)
OP_ACT_COUNTS = WallOperation(ACT_COUNTS, Asked.ACTS)
OP_DEPLOYS = WallOperation(DEPLOYS, Asked.ACTS)
OP_ENABLE_WEBHOOK = WallOperation(ENABLE_WEBHOOK, Asked.WEBHOOKS)
OP_EXPORT_DUMP = WallOperation(EXPORT_DUMP, Asked.EXPORTS)
OP_TELEMETRY = WallOperation(TELEMETRY, Asked.TELEMETRY)
OP_UNIT_COUNTS = WallOperation(UNIT_COUNTS, Asked.UNIT_COUNTS)
OP_UNIT_NODES = WallOperation(UNIT_NODES, Asked.UNIT_NODES)
OP_GRANTS = WallOperation(GRANTS, Asked.GRANTS)
OP_KIND_VERSIONS = WallOperation(KIND_VERSIONS, Asked.KIND_VERSIONS)
OP_STATEMENT = WallOperation(STATEMENT, Asked.STATEMENT)
OP_AS_OF = WallOperation(AS_OF, Asked.AS_OF)
OP_DATED = WallOperation(DATED, Asked.DATED)
OP_AGENT_KEYS = WallOperation(AGENT_KEYS, Asked.AGENT_KEYS)
OP_ADD_TOKEN_KEY = WallOperation(ADD_TOKEN_KEY, Asked.TOKEN_KEYS)
OP_TOKEN_KEYS = WallOperation(TOKEN_KEYS, Asked.TOKEN_KEYS)
OP_TOKEN_KEY_SETTINGS = WallOperation(TOKEN_KEY_SETTINGS, Asked.TOKEN_KEYS)
OP_GRAPH = WallOperation(GRAPH, Asked.GRAPH)
OP_RESERVE_EFFECT =WallOperation(RESERVE_EFFECT, Asked.EFFECT_RESERVE)
OP_CONFIRM_EFFECT = WallOperation(CONFIRM_EFFECT, Asked.EFFECT_CONFIRM)
OP_RELEASE_EFFECT = WallOperation(RELEASE_EFFECT, Asked.EFFECT_RELEASE)
OP_RECONCILE_EFFECT = WallOperation(RECONCILE_EFFECT, Asked.EFFECT_RECONCILE)


def path_of(route: Route, ids: dict[str, str]) -> str:
    """The path of a route with the ids it names filled in. A wall whose product the ids do not name (one founded alone, which is of no
    product, or one a front of contract 27 placed) is named by the path contract 27 gave it."""
    path = route.path
    if path.startswith(UNDER_PRODUCT) and "product" not in ids:
        path = UNDER_WALL + path[len(UNDER_PRODUCT):]
    for name, identity in ids.items():
        path = path.replace("{" + name + "}", identity)
    return path


def product_header(target: str) -> dict[str, str]:
    """The product header of a request to `target`: the product its path names, or none for a path under no product."""
    segments = target.split("/")
    return {PRODUCT_HEADER: segments[3]} if segments[1:3] == ["v1", "products"] and len(segments) > 3 else {}


def read_hash(asked: Asked, target: Id) -> bytes:
    """The hash a read's claim signs: the read tag, what it asks and the id it asks of (`Asked::hash`)."""
    return leaf(Domain.COMMAND, [f_text(READ_TAG), f_int(int(asked)), f_id(target)])


def read_named_hash(asked: Asked, target: Id, name: str) -> bytes:
    """The hash a read of a name signs: so a read signed for one name is no read of another (`Asked::named`)."""
    return leaf(Domain.COMMAND, [f_text(READ_TAG), f_int(int(asked)), f_id(target), f_text(name)])


def read_numbered_hash(asked: Asked, target: Id, number: int) -> bytes:
    """The hash a read of a number signs: the read tag, what it asks, the wall and the number, so a read signed for one number is no read of another (`Asked::numbered`)."""
    return leaf(Domain.COMMAND, [f_text(READ_TAG), f_int(int(asked)), f_id(target), f_int(number)])


def deploy_hash(wall: Id, target: Target) -> bytes:
    """The hash the proof of a deploy signs for `wall` (the project or the wall moved): the read tag, what is asked and the environment."""
    return leaf(Domain.COMMAND, [f_text(READ_TAG), f_int(int(Asked.DEPLOY)), f_id(wall), f_text(target)])


def written_hash(wall: Id, text: str) -> bytes:
    """The hash the proof of an act body written with names signs: the wall and the body's exact text."""
    return leaf(Domain.COMMAND, [f_text(READ_TAG), f_int(int(Asked.WRITTEN)), f_id(wall), f_text(text)])


def looked_hash(unit: Id, names: list[str]) -> bytes:
    """The hash the proof of a read of a unit by fact names signs: the unit and the names in the order asked."""
    return leaf(Domain.COMMAND, [f_text(READ_TAG), f_int(int(Asked.LOOKED)), f_id(unit), *[f_text(name) for name in names]])


def request_hash(method: str, target: str, body: bytes) -> bytes:
    """The hash the portal signs for a platform request: its method, its path with its query, and its body's bytes (`request_hash`)."""
    return leaf(Domain.COMMAND, [f_text(PLATFORM_TAG), f_text(method), f_text(target), f_bytes(body)])


def operation_hash(operation: WallOperation, wall: Id, target: str, body: bytes) -> bytes:
    """The hash a wall operation's proof signs (`Asked::request`): the read tag, what the route asks, the wall, the route's method, the
    exact target and the body's exact bytes. The front hashes a GET's path with its query and a POST's path alone
    (crates/serve/src/lib.rs `Parsed::read`), and a GET's body is empty bytes."""
    return leaf(Domain.COMMAND, [f_text(READ_TAG), f_int(int(operation.asked)), f_id(wall), f_text(operation.route.method), f_text(target), f_bytes(body)])


def query_value(text: str) -> str:
    """A query value percent-encoded as the front reads it."""
    return quote(text, safe="")


def proof_body(received: Received) -> ProofBody:
    """The proof of `received` as a body or the proof header carries it, its fields in the one order the SDK sends them."""
    body: ProofBody = {
        "id": received.claim.id,
        "origin": received.claim.origin,
        "agent": received.claim.agent,
        "action": received.claim.action,
        "key": received.key,
        "signature": to_base64(received.signature),
    }
    if isinstance(received.claim.custom, CustomKey):
        body["custom"] = received.claim.custom.text
    return body
