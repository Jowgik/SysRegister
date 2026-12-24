#!/usr/bin/env python3
"""The route tables of both SDKs, made from docs/contract.json (the front's own answer to `GET /v1/contract`, committed).

    python3 sdk/python/scripts/routes.py typescript > sdk/typescript/src/routes.ts
    python3 sdk/python/scripts/routes.py python > sdk/python/src/sysregister/routes.py
    python3 sdk/python/scripts/routes.py check

Every route's method and path, and the routes' order, are the contract's; this file holds only the name each SDK calls a route
by, keyed by the route. A route of the contract with no name, a name for a route the contract does not hold, two routes under
one name, or a method other than GET and POST is refused, so neither table holds a route the front does not serve or misses
one it does. `check` names each committed table that is not this generator's text (scripts/docs/facts.py reads it too).

A build tool (ban 15 allows Python for tooling): standard library only, exact strings (ban 4).
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CONTRACT = ROOT / "docs" / "contract.json"
TYPESCRIPT = ROOT / "sdk" / "typescript" / "src" / "routes.ts"
PYTHON = ROOT / "sdk" / "python" / "src" / "sysregister" / "routes.py"
METHODS = ("GET", "POST")

# The name each SDK calls a route by: (TypeScript's key of `routes`, Python's constant). The method and the path are the contract's.
NAMES: dict[str, tuple[str, str]] = {
    "GET /v1/contract": ("contract", "CONTRACT"),
    "POST /v1/walls": ("organizations", "WALLS"),
    "POST /v1/walls/{wall}/founding": ("creation", "FOUNDING"),
    "POST /v1/products/{product}/walls/{wall}/acts": ("acts", "ACTS"),
    "POST /v1/products/{product}/walls/{wall}/reads": ("reads", "READS"),
    "GET /v1/products/{product}/walls/{wall}/outcomes/{transaction}": ("outcome", "OUTCOME"),
    "GET /v1/products/{product}/walls/{wall}/replay": ("replay", "REPLAY"),
    "POST /v1/products/{product}/walls/{wall}/deploy": ("deploy", "DEPLOY"),
    "GET /v1/platform": ("platform", "PLATFORM"),
    "POST /v1/platform/developer": ("developer", "DEVELOPER"),
    "POST /v1/platform/products": ("products", "PRODUCTS"),
    "GET /v1/platform/products": ("productsOf", "PRODUCTS_OF"),
    "POST /v1/platform/products/{product}/members": ("members", "PRODUCT_MEMBERS"),
    "POST /v1/products/{product}/walls/{wall}/acts/named": ("namedAct", "NAMED_ACT"),
    "POST /v1/products/{product}/walls/{wall}/units/{unit}/named": ("namedUnit", "NAMED_UNIT"),
    "POST /v1/platform/products/{product}/live": ("live", "PRODUCT_LIVE"),
    "GET /v1/products/{product}/walls/{wall}/nodes/{node}/members": ("nodeMembers", "NODE_MEMBERS"),
    "GET /v1/products/{product}/walls/{wall}/units": ("unitsOf", "UNITS_OF"),
    "GET /v1/products/{product}/walls/{wall}/units/count": ("unitCounts", "UNIT_COUNTS"),
    "GET /v1/products/{product}/walls/{wall}/units/{unit}/versions": ("unitVersions", "UNIT_VERSIONS"),
    "GET /v1/products/{product}/walls/{wall}/kinds": ("kinds", "KINDS"),
    "GET /v1/products/{product}/walls/{wall}/heads/{number}": ("heads", "HEADS"),
    "GET /v1/products/{product}/walls/{wall}/kinds/{kind}/declaring": ("kindDeclaring", "KIND_DECLARING"),
    "GET /v1/keys/{key}/place": ("place", "PLACE"),
    "POST /v1/platform/products/{product}/keys": ("newKey", "NEW_KEY"),
    "GET /v1/platform/products/{product}/keys": ("keysOf", "KEYS_OF"),
    "POST /v1/platform/products/{product}/keys/{key}/end": ("endKey", "END_KEY"),
    "POST /v1/platform/products/{product}/delete": ("delete", "PRODUCT_DELETE"),
    "GET /v1/products/{product}/walls/{wall}/usage": ("usage", "USAGE"),
    "GET /v1/products/{product}/walls/{wall}/acts": ("actsOf", "ACTS_OF"),
    "GET /v1/products/{product}/walls/{wall}/acts/count": ("actCounts", "ACT_COUNTS"),
    "GET /v1/products/{product}/walls/{wall}/webhooks": ("webhooks", "WEBHOOKS"),
    "POST /v1/products/{product}/walls/{wall}/webhooks": ("addWebhook", "ADD_WEBHOOK"),
    "POST /v1/products/{product}/walls/{wall}/webhooks/{endpoint}/enable": ("enableWebhook", "ENABLE_WEBHOOK"),
    "GET /v1/products/{product}/walls/{wall}/readiness-runs": ("readinessRuns", "READINESS_RUNS"),
    "POST /v1/products/{product}/walls/{wall}/readiness-runs": ("addReadinessRun", "ADD_READINESS_RUN"),
    "POST /v1/products/{product}/walls/{wall}/exports": ("exports", "EXPORTS"),
    "GET /v1/products/{product}/walls/{wall}/exports/{through}": ("exportDump", "EXPORT_DUMP"),
    "POST /v1/products/{product}/walls/{wall}/verify": ("verify", "VERIFY"),
    "GET /v1/products/{product}/walls/{wall}/deploys": ("deploys", "DEPLOYS"),
    "GET /v1/products/{product}/walls/{wall}/telemetry": ("telemetry", "TELEMETRY"),
    "GET /v1/platform/telemetry": ("platformTelemetry", "PLATFORM_TELEMETRY"),
    "POST /v1/platform/organizations/{organization}/developers": ("invitedDeveloper", "INVITED_DEVELOPER"),
    "POST /v1/platform/products/{product}/rename": ("renameProduct", "PRODUCT_RENAME"),
    "POST /v1/platform/products/{product}/stop": ("stopProduct", "PRODUCT_STOP"),
    "POST /v1/platform/products/{product}/restore": ("restoreProduct", "PRODUCT_RESTORE"),
    "POST /v1/platform/products/{product}/admin/stop": ("adminStopProduct", "PRODUCT_ADMIN_STOP"),
    "POST /v1/platform/products/{product}/admin/restore": ("adminRestoreProduct", "PRODUCT_ADMIN_RESTORE"),
    "POST /v1/platform/products/{product}/members/{member}/remove": ("removeMember", "PRODUCT_MEMBER_REMOVE"),
    "GET /v1/products/{product}/walls/{wall}/agents/{agent}/keys": ("agentKeys", "AGENT_KEYS"),
    "GET /v1/products/{product}/walls/{wall}/units/{unit}/nodes": ("unitNodes", "UNIT_NODES"),
    "GET /v1/products/{product}/walls/{wall}/grants": ("grants", "GRANTS"),
    "GET /v1/products/{product}/walls/{wall}/kinds/{kind}/versions": ("kindVersions", "KIND_VERSIONS"),
    "GET /v1/platform/operations": ("platformOperations", "PLATFORM_OPERATIONS"),
    "POST /v1/products/{product}/walls/{wall}/token-keys": ("addTokenKey", "ADD_TOKEN_KEY"),
    "GET /v1/products/{product}/walls/{wall}/token-keys": ("tokenKeys", "TOKEN_KEYS"),
    "POST /v1/products/{product}/walls/{wall}/token-keys/{publishable}/settings": ("tokenKeySettings", "TOKEN_KEY_SETTINGS"),
    "GET /v1/products/{product}/walls/{wall}/units/{unit}/statement": ("statement", "STATEMENT"),
    "GET /v1/products/{product}/walls/{wall}/units/{unit}/as-of": ("asOf", "AS_OF"),
    "GET /v1/products/{product}/walls/{wall}/units/{unit}/dated": ("dated", "DATED"),
    "POST /v1/products/{product}/walls/{wall}/sign-in": ("signIn", "SIGN_IN"),
    "POST /v1/products/{product}/walls/{wall}/graph": ("graph", "GRAPH"),
}

MADE = "Made by sdk/python/scripts/routes.py from docs/contract.json, the front's own answer to `GET /v1/contract`: never edited by hand."


class Unwritable(Exception):
    """The contract holds a route the generator cannot name or write, or a name names no route of the contract."""


class Named:
    """One route of the contract under the names the two SDKs call it by."""

    def __init__(self, method: str, path: str, typescript: str, python: str) -> None:
        self.method = method
        self.path = path
        self.typescript = typescript
        self.python = python


def named_routes(text: str) -> list[Named]:
    """Every route of the contract's text, in its order, each with its two names; refused when a route and a name do not pair."""
    data = json.loads(text)
    if not isinstance(data, dict) or "routes" not in data or not isinstance(data["routes"], list):
        raise Unwritable("docs/contract.json holds no routes list")
    named: list[Named] = []
    held: set[str] = set()
    for route in data["routes"]:
        if not isinstance(route, dict) or not isinstance(route.get("method"), str) or not isinstance(route.get("path"), str):
            raise Unwritable("a route of docs/contract.json is not an object with a method and a path")
        method, path = str(route["method"]), str(route["path"])
        if method not in METHODS:
            raise Unwritable(f"{method} {path}: the method is not GET or POST")
        key = f"{method} {path}"
        if key in held:
            raise Unwritable(f"{key}: the contract holds it twice")
        if key not in NAMES:
            raise Unwritable(f"{key}: the contract holds it and routes.py names it in neither SDK")
        held.add(key)
        typescript, python = NAMES[key]
        named.append(Named(method, path, typescript, python))
    for key in NAMES:
        if key not in held:
            raise Unwritable(f"{key}: routes.py names it and the contract does not hold it")
    for side, names in (("TypeScript", [each.typescript for each in named]), ("Python", [each.python for each in named])):
        if len(set(names)) != len(names):
            raise Unwritable(f"two routes share one {side} name")
    return named


def typescript(named: list[Named]) -> str:
    """The text of sdk/typescript/src/routes.ts."""
    lines = [
        f"// {MADE}",
        "// Written again by: python3 sdk/python/scripts/routes.py typescript > sdk/typescript/src/routes.ts",
        "",
        'import type { Route } from "./wire.js";',
        "",
        "/** Every route of the front, in the contract's order (docs/contract.json, crates/serve/src/route.rs `routes!`). */",
        "export const routes = {",
    ]
    for each in named:
        lines.append(f"  {each.typescript}: {{ name: {json.dumps(each.typescript)}, method: {json.dumps(each.method)}, path: {json.dumps(each.path)} }},")
    lines.append("} as const satisfies { [name: string]: Route };")
    return "\n".join(lines) + "\n"


def python(named: list[Named]) -> str:
    """The text of sdk/python/src/sysregister/routes.py."""
    lines = [
        f'"""{MADE}',
        "",
        "Written again by: python3 sdk/python/scripts/routes.py python > sdk/python/src/sysregister/routes.py",
        "Every route of the front, in the contract's order (docs/contract.json, crates/serve/src/route.rs `routes!`).",
        '"""',
        "",
        "from __future__ import annotations",
        "",
        "from dataclasses import dataclass",
        "from typing import Literal",
        "",
        "__all__ = [",
        '    "Route",',
    ]
    for each in named:
        lines.append(f"    {json.dumps(each.python)},")
    lines += [
        "]",
        "",
        "",
        "@dataclass(frozen=True)",
        "class Route:",
        "    method: Literal[\"GET\", \"POST\"]",
        "    path: str",
        '    """The path, each id the route names written `{name}`, as the contract shows it."""',
        "",
        "",
    ]
    for each in named:
        lines.append(f"{each.python} = Route({json.dumps(each.method)}, {json.dumps(each.path)})")
    return "\n".join(lines) + "\n"


def faults() -> list[str]:
    """Each committed table that is not the text the contract makes, or the reason no table can be made."""
    try:
        contract = json.loads(CONTRACT.read_text(encoding="utf-8"))
        version = contract.get("version")
        if not isinstance(version, int) or isinstance(version, bool) or version < 1:
            raise Unwritable("the contract has no positive integer version")
        named = named_routes(CONTRACT.read_text(encoding="utf-8"))
    except (Unwritable, ValueError) as refused:
        return [f"the SDKs' route tables cannot be made: {refused}"]
    found: list[str] = []
    for table, text in ((TYPESCRIPT, typescript(named)), (PYTHON, python(named))):
        if not table.is_file() or table.read_text(encoding="utf-8") != text:
            found.append(f"{table.relative_to(ROOT)} is not the route table docs/contract.json makes (sdk/python/scripts/routes.py)")
    versions = (
        (ROOT / "crates/contract/src/lib.rs", f"pub const CONTRACT_VERSION: i64 = {version};"),
        (ROOT / "sdk/typescript/src/wire.ts", f"export const CONTRACT_VERSION = {version};"),
        (ROOT / "sdk/python/src/sysregister/wire.py", f"CONTRACT_VERSION = {version}"),
    )
    for path, expected in versions:
        if not path.is_file() or expected not in path.read_text(encoding="utf-8"):
            found.append(f"{path.relative_to(ROOT)} does not name contract version {version} (crates/contract/src/lib.rs and docs/contract.json own it)")
    return found


def main(arguments: list[str]) -> int:
    if arguments == ["typescript"]:
        sys.stdout.write(typescript(named_routes(CONTRACT.read_text(encoding="utf-8"))))
        return 0
    if arguments == ["python"]:
        sys.stdout.write(python(named_routes(CONTRACT.read_text(encoding="utf-8"))))
        return 0
    if arguments == ["check"]:
        found = faults()
        for fault in found:
            print(fault, file=sys.stderr)
        return 1 if found else 0
    print("usage: routes.py typescript | python | check", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
