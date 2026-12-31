"""Made by sdk/python/scripts/routes.py from docs/contract.json, the front's own answer to `GET /v1/contract`: never edited by hand.

Written again by: python3 sdk/python/scripts/routes.py python > sdk/python/src/sysregister/routes.py
Every route of the front, in the contract's order (docs/contract.json, crates/serve/src/route.rs `routes!`).
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal

__all__ = [
    "Route",
    "CONTRACT",
    "WALLS",
    "FOUNDING",
    "ACTS",
    "READS",
    "OUTCOME",
    "REPLAY",
    "DEPLOY",
    "PLATFORM",
    "DEVELOPER",
    "PRODUCTS",
    "PRODUCTS_OF",
    "PRODUCT_MEMBERS",
    "NAMED_ACT",
    "NAMED_UNIT",
    "PRODUCT_LIVE",
    "NODE_MEMBERS",
    "UNITS_OF",
    "UNIT_COUNTS",
    "UNIT_VERSIONS",
    "KINDS",
    "HEADS",
    "KIND_DECLARING",
    "PLACE",
    "NEW_KEY",
    "KEYS_OF",
    "END_KEY",
    "PRODUCT_DELETE",
    "USAGE",
    "ACTS_OF",
    "ACT_COUNTS",
    "WEBHOOKS",
    "ADD_WEBHOOK",
    "ENABLE_WEBHOOK",
    "READINESS_RUNS",
    "ADD_READINESS_RUN",
    "EXPORTS",
    "EXPORT_DUMP",
    "VERIFY",
    "DEPLOYS",
    "TELEMETRY",
    "PLATFORM_TELEMETRY",
    "INVITED_DEVELOPER",
    "PRODUCT_RENAME",
    "PRODUCT_STOP",
    "PRODUCT_RESTORE",
    "PRODUCT_ADMIN_STOP",
    "PRODUCT_ADMIN_RESTORE",
    "PRODUCT_ADMIN_DELETE",
    "PRODUCT_ADMIN_ROLLBACK",
    "PRODUCT_MEMBER_REMOVE",
    "AGENT_KEYS",
    "UNIT_NODES",
    "GRANTS",
    "KIND_VERSIONS",
    "PLATFORM_OPERATIONS",
    "ADD_TOKEN_KEY",
    "TOKEN_KEYS",
    "TOKEN_KEY_SETTINGS",
    "STATEMENT",
    "AS_OF",
    "DATED",
    "SIGN_IN",
    "GRAPH",
    "RESERVE_EFFECT",
    "CONFIRM_EFFECT",
    "RELEASE_EFFECT",
    "RECONCILE_EFFECT",
]


@dataclass(frozen=True)
class Route:
    method: Literal["GET", "POST"]
    path: str
    """The path, each id the route names written `{name}`, as the contract shows it."""


CONTRACT = Route("GET", "/v1/contract")
WALLS = Route("POST", "/v1/walls")
FOUNDING = Route("POST", "/v1/walls/{wall}/founding")
ACTS = Route("POST", "/v1/products/{product}/walls/{wall}/acts")
READS = Route("POST", "/v1/products/{product}/walls/{wall}/reads")
OUTCOME = Route("GET", "/v1/products/{product}/walls/{wall}/outcomes/{transaction}")
REPLAY = Route("GET", "/v1/products/{product}/walls/{wall}/replay")
DEPLOY = Route("POST", "/v1/products/{product}/walls/{wall}/deploy")
PLATFORM = Route("GET", "/v1/platform")
DEVELOPER = Route("POST", "/v1/platform/developer")
PRODUCTS = Route("POST", "/v1/platform/products")
PRODUCTS_OF = Route("GET", "/v1/platform/products")
PRODUCT_MEMBERS = Route("POST", "/v1/platform/products/{product}/members")
NAMED_ACT = Route("POST", "/v1/products/{product}/walls/{wall}/acts/named")
NAMED_UNIT = Route("POST", "/v1/products/{product}/walls/{wall}/units/{unit}/named")
PRODUCT_LIVE = Route("POST", "/v1/platform/products/{product}/live")
NODE_MEMBERS = Route("GET", "/v1/products/{product}/walls/{wall}/nodes/{node}/members")
UNITS_OF = Route("GET", "/v1/products/{product}/walls/{wall}/units")
UNIT_COUNTS = Route("GET", "/v1/products/{product}/walls/{wall}/units/count")
UNIT_VERSIONS = Route("GET", "/v1/products/{product}/walls/{wall}/units/{unit}/versions")
KINDS = Route("GET", "/v1/products/{product}/walls/{wall}/kinds")
HEADS = Route("GET", "/v1/products/{product}/walls/{wall}/heads/{number}")
KIND_DECLARING = Route("GET", "/v1/products/{product}/walls/{wall}/kinds/{kind}/declaring")
PLACE = Route("GET", "/v1/keys/{key}/place")
NEW_KEY = Route("POST", "/v1/platform/products/{product}/keys")
KEYS_OF = Route("GET", "/v1/platform/products/{product}/keys")
END_KEY = Route("POST", "/v1/platform/products/{product}/keys/{key}/end")
PRODUCT_DELETE = Route("POST", "/v1/platform/products/{product}/delete")
USAGE = Route("GET", "/v1/products/{product}/walls/{wall}/usage")
ACTS_OF = Route("GET", "/v1/products/{product}/walls/{wall}/acts")
ACT_COUNTS = Route("GET", "/v1/products/{product}/walls/{wall}/acts/count")
WEBHOOKS = Route("GET", "/v1/products/{product}/walls/{wall}/webhooks")
ADD_WEBHOOK = Route("POST", "/v1/products/{product}/walls/{wall}/webhooks")
ENABLE_WEBHOOK = Route("POST", "/v1/products/{product}/walls/{wall}/webhooks/{endpoint}/enable")
READINESS_RUNS = Route("GET", "/v1/products/{product}/walls/{wall}/readiness-runs")
ADD_READINESS_RUN = Route("POST", "/v1/products/{product}/walls/{wall}/readiness-runs")
EXPORTS = Route("POST", "/v1/products/{product}/walls/{wall}/exports")
EXPORT_DUMP = Route("GET", "/v1/products/{product}/walls/{wall}/exports/{through}")
VERIFY = Route("POST", "/v1/products/{product}/walls/{wall}/verify")
DEPLOYS = Route("GET", "/v1/products/{product}/walls/{wall}/deploys")
TELEMETRY = Route("GET", "/v1/products/{product}/walls/{wall}/telemetry")
PLATFORM_TELEMETRY = Route("GET", "/v1/platform/telemetry")
INVITED_DEVELOPER = Route("POST", "/v1/platform/organizations/{organization}/developers")
PRODUCT_RENAME = Route("POST", "/v1/platform/products/{product}/rename")
PRODUCT_STOP = Route("POST", "/v1/platform/products/{product}/stop")
PRODUCT_RESTORE = Route("POST", "/v1/platform/products/{product}/restore")
PRODUCT_ADMIN_STOP = Route("POST", "/v1/platform/products/{product}/admin/stop")
PRODUCT_ADMIN_RESTORE = Route("POST", "/v1/platform/products/{product}/admin/restore")
PRODUCT_ADMIN_DELETE = Route("POST", "/v1/platform/products/{product}/admin/delete")
PRODUCT_ADMIN_ROLLBACK = Route("POST", "/v1/platform/products/{product}/admin/rollback")
PRODUCT_MEMBER_REMOVE = Route("POST", "/v1/platform/products/{product}/members/{member}/remove")
AGENT_KEYS = Route("GET", "/v1/products/{product}/walls/{wall}/agents/{agent}/keys")
UNIT_NODES = Route("GET", "/v1/products/{product}/walls/{wall}/units/{unit}/nodes")
GRANTS = Route("GET", "/v1/products/{product}/walls/{wall}/grants")
KIND_VERSIONS = Route("GET", "/v1/products/{product}/walls/{wall}/kinds/{kind}/versions")
PLATFORM_OPERATIONS = Route("GET", "/v1/platform/operations")
ADD_TOKEN_KEY = Route("POST", "/v1/products/{product}/walls/{wall}/token-keys")
TOKEN_KEYS = Route("GET", "/v1/products/{product}/walls/{wall}/token-keys")
TOKEN_KEY_SETTINGS = Route("POST", "/v1/products/{product}/walls/{wall}/token-keys/{publishable}/settings")
STATEMENT = Route("GET", "/v1/products/{product}/walls/{wall}/units/{unit}/statement")
AS_OF = Route("GET", "/v1/products/{product}/walls/{wall}/units/{unit}/as-of")
DATED = Route("GET", "/v1/products/{product}/walls/{wall}/units/{unit}/dated")
SIGN_IN = Route("POST", "/v1/products/{product}/walls/{wall}/sign-in")
GRAPH = Route("POST", "/v1/products/{product}/walls/{wall}/graph")
RESERVE_EFFECT = Route("POST", "/v1/products/{product}/walls/{wall}/effects/reserve")
CONFIRM_EFFECT = Route("POST", "/v1/products/{product}/walls/{wall}/effects/confirm")
RELEASE_EFFECT = Route("POST", "/v1/products/{product}/walls/{wall}/effects/release")
RECONCILE_EFFECT = Route("POST", "/v1/products/{product}/walls/{wall}/effects/reconcile")
