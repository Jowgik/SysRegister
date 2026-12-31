#!/usr/bin/env python3
"""The route tables, the request bodies and the answers of both SDKs, made from docs/contract.json (the front's own answer to `GET /v1/contract`, committed).

    python3 sdk/python/scripts/routes.py typescript > sdk/typescript/src/routes.ts
    python3 sdk/python/scripts/routes.py python > sdk/python/src/sysregister/routes.py
    python3 sdk/python/scripts/routes.py typescript-bodies > sdk/typescript/src/bodies.ts
    python3 sdk/python/scripts/routes.py python-bodies > sdk/python/src/sysregister/bodies.py
    python3 sdk/python/scripts/routes.py typescript-answers > sdk/typescript/src/answers.ts
    python3 sdk/python/scripts/routes.py python-answers > sdk/python/src/sysregister/answers.py
    python3 sdk/python/scripts/routes.py check [routes | bodies | answers]

Every route's method and path, and the routes' order, are the contract's; this file holds only the name each SDK calls a route
by, keyed by the route. A route of the contract with no name, a name for a route the contract does not hold, two routes under
one name, or a method other than GET and POST is refused, so neither table holds a route the front does not serve or misses
one it does. `check` names each committed file that is not this generator's text (scripts/docs/facts.py reads it too).

An answer's type and its decoder are made from the schema the contract shows of it: every field, its type, whether it is left out
or null, and its words. The contract names no type, so SHAPES holds what the contract does not say: the name the SDKs call a shape
by, the few fields they call by another name than the contract's, and the closed words they type. A shape SHAPES does not name is
made under a name of its place, so a field the contract adds reaches both SDKs by running this file again.

A request body's type is made the same way from the schema the contract shows of it: one type for each route's body, and one for each
object the bodies hold. A field keeps the contract's own name, as a body is sent as it is written, and one the contract says is left
out or null is left out: the SDKs send no null. BODIES holds what the contract does not say, as SHAPES does for the answers.

A build tool (ban 15 allows Python for tooling): standard library only, exact strings (ban 4).
"""

from __future__ import annotations

import json
import keyword
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[3]
CONTRACT = ROOT / "docs" / "contract.json"
TYPESCRIPT = ROOT / "sdk" / "typescript" / "src" / "routes.ts"
PYTHON = ROOT / "sdk" / "python" / "src" / "sysregister" / "routes.py"
TYPESCRIPT_BODIES = ROOT / "sdk" / "typescript" / "src" / "bodies.ts"
PYTHON_BODIES = ROOT / "sdk" / "python" / "src" / "sysregister" / "bodies.py"
TYPESCRIPT_ANSWERS = ROOT / "sdk" / "typescript" / "src" / "answers.ts"
PYTHON_ANSWERS = ROOT / "sdk" / "python" / "src" / "sysregister" / "answers.py"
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
    "POST /v1/platform/products/{product}/admin/delete": ("adminDeleteProduct", "PRODUCT_ADMIN_DELETE"),
    "POST /v1/platform/products/{product}/admin/rollback": ("adminRollbackProduct", "PRODUCT_ADMIN_ROLLBACK"),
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
    "POST /v1/products/{product}/walls/{wall}/effects/reserve": ("reserveEffect", "RESERVE_EFFECT"),
    "POST /v1/products/{product}/walls/{wall}/effects/confirm": ("confirmEffect", "CONFIRM_EFFECT"),
    "POST /v1/products/{product}/walls/{wall}/effects/release": ("releaseEffect", "RELEASE_EFFECT"),
    "POST /v1/products/{product}/walls/{wall}/effects/reconcile": ("reconcileEffect", "RECONCILE_EFFECT"),
}

MADE = "Made by sdk/python/scripts/routes.py from docs/contract.json, the front's own answer to `GET /v1/contract`: never edited by hand."


class Case(NamedTuple):
    """One alternative of an answer whose field `by` says which fields it uses: the field's value, TypeScript's `case`, Python's class and the fields used."""

    value: bool | str
    typescript: str
    python: str
    fields: tuple[str, ...]
    held: tuple[str, ...] = ()
    """The fields this alternative always holds, where the contract marks them left out or null for another one."""


class Absent(NamedTuple):
    """An object an answer leaves out, typed as a case of its own: the SDKs' name of the field, of the union and of Python's class for none."""

    field: str
    union: str
    python: str


class Shape(NamedTuple):
    """What the SDKs say of one shape of an answer and the contract does not."""

    name: str
    """The type's name in both SDKs."""
    order: tuple[str, ...] = ()
    """The contract's fields in the order the SDKs' type holds them; a field not listed comes after them, in the contract's order."""
    typescript: dict[str, str] = {}
    """TypeScript's name of a field, where it is not the contract's in camel case."""
    python: dict[str, str] = {}
    """Python's name of a field, where it is not the contract's in snake case."""
    reads: dict[str, str] = {}
    """How a field is read where its type does not say it: id, whole, number, code, cursor, target or secret."""
    words: dict[str, tuple[str, ...]] = {}
    """The closed words a text field holds."""
    fact: bool = False
    """The type's number and the value are read as one typed fact value."""
    typed: bool = False
    """Python's class keeps the type's number beside the fact's value."""
    by: str = ""
    """The field that tells the alternatives in `cases` apart."""
    cases: tuple[Case, ...] = ()
    tag: str = ""
    """TypeScript's `case` of the type where it is one of a union."""
    absent: dict[str, Absent] = {}
    base: str = ""
    """Python's class this one extends."""
    older: tuple[str, ...] = ()
    """The fields a front of an older contract, which the SDKs still read, leaves out."""


TARGET = ("sandbox", "production")

# Each shape the SDKs name, by its place: the route's name in TypeScript, `page` for a page of its answer, then the fields that lead to it.
SHAPES: dict[str, Shape] = {
    "creation": Shape(
        "CreationAnswer",
        ("outcome", "key", "transaction", "time", "code", "first", "started", "count", "firstTime", "lastTime", "actor"),
        reads={"code": "code"},
        words={"outcome": ("applied", "refused", "repeated", "unproven")},
        older=("code", "says", "next", "units", "started", "suggestions"),
    ),
    "acts": Shape(
        "ActAnswer",
        reads={"code": "code"},
        by="outcome",
        cases=(
            Case("applied", "applied", "ActApplied", ("transaction", "time", "units", "started", "first"), ("transaction", "time")),
            Case("refused", "refused", "ActRefused", ("code", "transaction", "time", "says", "next", "units", "suggestions", "first"), ("code", "transaction", "time")),
            Case("repeated", "repeated", "ActRepeated", ("code", "transaction", "time", "says", "next", "units", "suggestions", "first", "count", "firstTime", "lastTime", "actor"), ("code", "transaction", "time")),
            Case("unproven", "unproven", "ActUnproven", ("code", "says", "next"), ("code",)),
        ),
        older=("says", "next", "units", "started", "suggestions"),
    ),
    "acts.suggestions": Shape("Suggestion", ("unit", "says")),
    "outcome": Shape(
        "TransactionOutcome",
        ("transaction", "outcome", "code", "reason", "time", "trigger", "agent", "action"),
        reads={"code": "code"},
        words={"outcome": ("applied", "refused")},
        older=("says", "next"),
    ),
    "outcome.block": Shape("SealedBlock", ("wall", "sequence", "previous", "wall_root", "entries", "head"), typescript={"wall": "organization", "wall_root": "organizationRoot"}),
    "outcome.block.entries": Shape("BlockEntry", ("table", "count", "root")),
    "outcome.call": Shape("ActCall"),
    "outcome.call.arguments": Shape("CallArgument"),
    "outcome.call.units": Shape("CallUnit"),
    "outcome.changed": Shape("ChangedVersion"),
    "outcome.changed.proof": Shape("LeafProof", ("index", "size", "path")),
    "outcome.facts": Shape("OutcomeFact"),
    "outcome.grant": Shape("HeldGrant"),
    "outcome.grant.scope": Shape("GrantClause"),
    "outcome.grant.scope.rule": Shape("KindRule", ("left", "operator", "right", "reads_time", "form")),
    "outcome.memberships": Shape("OutcomeMembership"),
    "outcome.moved": Shape("OutcomeMove"),
    "deploy": Shape(
        "DeployAnswer",
        ("project", "wall", "environment", "applied", "refused", "sealing", "next", "done"),
        reads={"environment": "target"},
        absent={"refused": Absent("refusal", "DeployRefusal", "NoDeployRefusal")},
    ),
    "deploy.applied": Shape("AppliedAct", ("wall", "transaction", "first"), older=("first",)),
    "deploy.refused": Shape(
        "MoveRefused",
        ("wall", "code", "transaction", "units", "says", "next", "suggestions", "unrecorded", "first", "count", "firstTime", "lastTime", "actor"),
        tag="refused",
        older=("says", "next", "suggestions", "first"),
    ),
    "deploy.refused.unrecorded": Shape("UnitsUnrecorded"),
    "deploy.kind_ends": Shape("KindEnds"),
    "deploy.kind_ends.ending": Shape("KindEnd", ("kind", "life", "ends"), words={"life": ("deprecated", "retired")}),
    "deploy.next": Shape(
        "Step",
        python={"class": "class_number"},
        reads={"version": "whole", "class": "whole"},
        by="act",
        cases=(
            Case("declare_facts", "declare_facts", "DeclareFacts", ("wall", "project", "reason", "attributes")),
            Case("declare_kind", "declare_kind", "DeclareKind", ("wall", "project", "reason", "kind", "version", "class", "body")),
            Case("move", "move", "Move", ("wall", "project", "reason", "kind", "version", "class", "body", "declaring")),
            Case("deprecate", "deprecate", "DeprecateKind", ("wall", "project", "reason", "kind")),
            Case("keep", "keep", "KeepKind", ("wall", "project", "reason", "kind")),
        ),
    ),
    "namedAct": Shape("Translation", ("body", "hash")),
    "namedUnit": Shape("NamedUnit", ("unit", "kind", "kind_version", "facts", "versions", "holdings", "links")),
    "namedUnit.facts": Shape(
        "NamedFactState",
        reads={"transaction": "id"},
        fact=True,
        by="stated",
        cases=(Case(True, "stated", "StatedFact", ("name", "value", "transaction")), Case(False, "unstated", "UnstatedFact", ("name",))),
    ),
    "namedUnit.holdings": Shape("Holding", ("measure", "balance", "transaction")),
    "namedUnit.links": Shape("LinkedUnit", ("field", "unit", "node")),
    "namedUnit.versions": Shape("NamedVersion", ("version", "transaction", "time", "facts")),
    "namedUnit.versions.facts": Shape("NamedVersionFact", ("name", "value", "stance", "line"), fact=True),
    "nodeMembers": Shape("NodeMembers", ("node", "kind", "version", "members")),
    "nodeMembers.members": Shape("NodeMember", ("atom", "member", "current", "changes")),
    "nodeMembers.members.changes": Shape("MemberChange", ("transaction", "time", "line", "joined", "sequence", "place", "count_after")),
    "unitsOf": Shape("KindUnits", ("kind", "units")),
    "unitsOf.units": Shape("KindUnit", ("unit", "kind", "version", "transaction", "startedAt")),
    "unitsOf.page": Shape("Page", ("kind", "units", "next"), reads={"next": "cursor"}, base="KindUnits"),
    "unitCounts": Shape("UnitCounts"),
    "unitCounts.kinds": Shape("KindCount"),
    "unitVersions": Shape("UnitVersions", ("unit", "kind", "kind_version", "versions")),
    "unitVersions.versions": Shape("UnitVersion", ("version", "transaction", "time", "facts")),
    "unitVersions.versions.facts": Shape("VersionFact", ("name", "attribute", "line", "value_type", "value", "stance"), fact=True, typed=True),
    "kinds": Shape("OrganizationKinds", ("wall", "kinds"), typescript={"wall": "organization"}),
    "kinds.kinds": Shape("HeldKind", ("class", "class_name", "name", "version", "transaction", "carried", "facts"), typescript={"class": "classNumber"}, python={"class": "class_number"}),
    "kinds.kinds.facts": Shape("KindFact", ("attribute", "name", "sensitive", "type", "limits", "required", "unique")),
    "kinds.kinds.facts.limits": Shape("FactLimits", reads={"high": "number", "low": "number"}),
    "kinds.kinds.node": Shape("NodeBody", ("access", "state")),
    "kinds.kinds.node.counts": Shape("PairBody", ("node_state", "member_state", "per_node", "per_member")),
    "kinds.kinds.node.counts.per_node": Shape("CountBody", ("lowest", "highest")),
    "kinds.kinds.operation": Shape("OperationBody", ("parameters", "expansion", "guards")),
    "kinds.kinds.operation.expansion": Shape("ExpansionStep", ("step", "says", "fields")),
    "kinds.kinds.operation.parameters": Shape("KindParameter", ("name", "holds")),
    "kinds.kinds.record": Shape("RecordBody", ("access", "state", "first", "steps", "rules", "value")),
    "kinds.kinds.record.steps": Shape("Transition"),
    "kinds.kinds.record.value": Shape("ValueBody", ("measures", "owe", "hold")),
    "kinds.kinds.transaction_kind": Shape("TransactionBody"),
    "kinds.kinds.transaction_kind.effects": Shape("KindEffect"),
    "heads": Shape("SignedHead", ("wall", "number", "head", "signature"), typescript={"wall": "organization"}),
    "kindDeclaring": Shape(
        "KindDeclaring",
        ("wall", "kind", "version", "transaction", "action", "block", "proof", "signature", "encoded"),
        typescript={"wall": "organization"},
    ),
    "kindDeclaring.action": Shape("SealedAction", ("id", "trigger", "node", "time", "kind", "kind_version", "leaf", "facts")),
    "kindDeclaring.action.facts": Shape("SealedFact", ("attribute", "value_type", "value")),
    "place": Shape(
        "PlaceAnswer",
        ("key", "name", "key_name", "reason", "developer", "tag", "role", "environment", "origin", "product", "project", "environment_wall"),
        reads={"environment": "target"},
        older=("product",),
    ),
    "place.project": Shape("Home", ("wall", "agent")),
    "newKey": Shape("IssuedKey", ("key", "name", "key_name", "reason", "developer", "tag", "role", "environment", "secret"), reads={"environment": "target", "secret": "secret"}),
    "keysOf": Shape("KeyList", ("product", "keys")),
    "keysOf.keys": Shape("ListedKey", ("key", "name", "key_name", "reason", "developer", "tag", "role", "environment", "began", "ended"), reads={"environment": "target"}),
    "delete": Shape("ProductDeleted", ("product", "state"), words={"state": ("closed",)}),
    "usage": Shape("Usage"),
    "usage.acts": Shape("UsageMeter"),
    "usage.days": Shape("UsageDay"),
    "usage.lastPauseAt": Shape("UsageTimeMeter"),
    "usage.period": Shape("UsagePeriod"),
    "actsOf": Shape("ActsList", ("acts", "next"), reads={"next": "cursor"}),
    "actsOf.acts": Shape("ActRow", ("id", "at", "agent", "outcome", "code", "words", "next"), words={"outcome": ("accepted", "refused")}, older=("updates",)),
    "actCounts": Shape("ActCounts"),
    "actCounts.codes": Shape("CodeCount"),
    "webhooks": Shape("Webhooks"),
    "webhooks.webhooks": Shape("Webhook", ("id", "url", "signingKeyId", "deliveries")),
    "webhooks.webhooks.deliveries": Shape("Delivery", ("at", "outcome", "httpStatus", "attempts"), words={"outcome": ("delivered", "failed")}),
    "readinessRuns": Shape("ReadinessRuns"),
    "readinessRuns.runs": Shape("ReadinessRun", ("id", "version", "openedAt", "closedAt", "checks")),
    "readinessRuns.runs.checks": Shape("ReadinessCheck", ("number", "outcome", "words"), words={"outcome": ("passed", "failed")}),
    "exports": Shape("ExportMade", ("id", "madeAt", "tables", "download")),
    "exports.tables": Shape("ExportTable", ("kind", "table", "historyTable", "rows")),
    "exportDump": Shape("ExportDump"),
    "exportDump.history": Shape("ExportHistory"),
    "exportDump.history.transactions": Shape("ExportTransaction"),
    "verify": Shape("Verified", ("kind", "id", "headSealedAt", "headRoot", "holds", "words"), words={"kind": ("record", "act")}),
    "deploys": Shape("DeployList", ("wall", "deploys"), older=("retired",)),
    "deploys.retired": Shape("RetiredKind"),
    "deploys.deploys": Shape("DeployRow", older=("says", "next", "updates")),
    "deploys.deploys.updates": Shape(
        "KindUpdate",
        ("tag", "kind", "version", "restores", "ends", "reason"),
        words={"tag": ("declared", "moved", "data_step", "deprecated", "end_moved", "retired", "kept", "rollback")},
    ),
    "deploys.deploys.carried": Shape("DeployedKind"),
    "telemetry": Shape("Telemetry"),
    "telemetry.walls": Shape("WallTelemetry"),
    "telemetry.walls.clients": Shape("ClientRequests"),
    "telemetry.walls.keys": Shape("KeyRequests"),
    "telemetry.walls.refusedProofs": Shape("RefusedProofs"),
    "telemetry.walls.requests": Shape("RequestRow"),
    "telemetry.walls.routes": Shape("RouteRequests"),
    "telemetry.walls.routes.classes": Shape("StatusClassRequests"),
    "invitedDeveloper": Shape("DeveloperInvited", ("developer", "organization", "membership")),
    "renameProduct": Shape("ProductRenamed", ("product", "name")),
    "stopProduct": Shape("ProductStopped", ("product", "state")),
    "restoreProduct": Shape("ProductRestored", ("product", "state", "keys")),
    "adminRollbackProduct": Shape("ProductRolledBack", ("product", "moved")),
    "removeMember": Shape("MemberRemoved", ("product", "developer", "state")),
    "agentKeys": Shape("AgentKeyList"),
    "agentKeys.grants": Shape("AgentGrant"),
    "agentKeys.keys": Shape("AgentKeyRow"),
    "unitNodes": Shape("UnitNodes", ("unit", "nodes", "next"), reads={"next": "cursor"}),
    "unitNodes.nodes": Shape("UnitNode"),
    "grants": Shape("GrantList", ("wall", "grants", "next"), reads={"next": "cursor"}),
    "kindVersions": Shape("KindVersions", ("wall", "kind", "versions", "dependents", "next"), reads={"next": "cursor"}),
    "kindVersions.versions": Shape("KindVersion", older=("update",)),
    "kindVersions.versions.dependsOn": Shape("KindDependence"),
    "platformOperations": Shape("PlatformOperations", reads={"next": "cursor"}),
    "platformOperations.environments": Shape("EnvironmentOperations"),
    "platformOperations.environments.agents": Shape("AgentOperations"),
    "platformOperations.products": Shape("ProductOperations"),
    "addTokenKey": Shape("TokenKey"),
    "addTokenKey.settings": Shape("TokenKeySettings"),
    "addTokenKey.settings.issuers": Shape("TokenIssuer"),
    "tokenKeys": Shape("TokenKeys", ("wall", "keys")),
    "statement": Shape("Statement"),
    "statement.lines": Shape("StatementLine"),
    "asOf": Shape("UnitAt"),
    "asOf.facts": Shape("UnitAtFact"),
    "asOf.holdings": Shape("NetHolding"),
    "dated": Shape("UnitDated"),
    "signIn": Shape("SignInAnswer", ("wall", "agent", "origin", "key")),
    "reserveEffect": Shape(
        "EffectAnswerBody",
        ("key", "state", "permit", "permitConsumed", "outboxState", "outboxOwner", "outboxClaimedUntil", "at"),
        words={
            "state": ("reserved", "applied", "unknown", "reconciled", "declined"),
            "outboxState": ("pending", "claimed", "delivered", "unknown", "reconciled", "declined"),
        },
    ),
}


class Words(NamedTuple):
    """The closed words a body's text field takes, a type of its own in both SDKs."""

    name: str
    words: tuple[str, ...]
    says: str


class Always(NamedTuple):
    """A second type of a body, for a sender that always sends fields the contract lets one leave out."""

    name: str
    fields: tuple[str, ...]


class Body(NamedTuple):
    """What the SDKs say of one request body, or of one object the bodies hold, and the contract does not."""

    name: str
    """The type's name in both SDKs. Two routes of one schema may share a name."""
    words: dict[str, Words] = {}
    """The closed words a text field takes; the contract's own words for the field name each."""
    always: tuple[Always, ...] = ()
    says: str = ""
    """What the type's comment says after the routes it is sent to."""


ENVIRONMENT = Words("Environment", ("sandbox", "live"), "The environment a wall belongs to (ADR 0005 section 3): its name on the wire is its case's name in lower case.")
DEPLOYED = Words("Target", TARGET, "The environment a deploy moves or a key is of, as the developer names it: the sandbox wall or the product's live wall.")
SUBJECT = Words("VerifySubject", ("record", "act"), "What `POST /v1/products/{product}/walls/{wall}/verify` checks: a record or an act.")
WORDS = (ENVIRONMENT, DEPLOYED, SUBJECT)

# Each body the SDKs name, by its place: the route's name in TypeScript, the form's number where the contract shows more than one, then the
# fields that lead to it; `proof` is the contract's own proof. A body with no name here is named by its place: `StopProductBody`.
BODIES: dict[str, Body] = {
    "proof": Body("ProofBody", says="A read's or an act's proof: the claim's ids, the key, the signature and the claim's custom key when it names one. Its wall is the path's."),
    "organizations": Body("IssueBody", words={"environment": ENVIRONMENT}),
    "creation": Body("CreationBody", words={"environment": ENVIRONMENT}),
    "creation.key": Body("KeyBody"),
    "acts": Body("ActsBody"),
    "acts.0": Body("ActBody", always=(Always("FactoredActBody", ("second_factor",)),)),
    "acts.0.second_factor": Body("FactorBody", says="The portal's word that a second factor was passed at `at`, for a live key's act."),
    "acts.1": Body("BodyActBody"),
    "reads": Body("ReadBody"),
    "deploy": Body("DeployBody", words={"environment": DEPLOYED}),
    "deploy.acts": Body("DeployActBody"),
    "developer": Body("StartBody"),
    "developer.carried": Body("CarriedBody", says="Both ids are sent, or the front refuses the body."),
    "products": Body("ProductBody"),
    "products.project": Body(
        "WallBody",
        always=(Always("OrganizationBody", ("command", "key")),),
        says="A developer who sends no command and no key has the front found the wall with the product's keeper.",
    ),
    "members": Body("MemberBody"),
    "namedAct": Body("NamedActRequest"),
    "namedUnit": Body("NamedReadRequest"),
    "live": Body("LiveBody"),
    "newKey": Body("NewKeyBody", words={"environment": DEPLOYED}),
    "endKey": Body("EndKeyBody"),
    "delete": Body("DeleteBody"),
    "addWebhook": Body("WebhookBody"),
    "addReadinessRun": Body("ReadinessBody"),
    "exports": Body("ExportBody"),
    "verify": Body("VerifyBody", words={"kind": SUBJECT}),
    "addTokenKey.issuers": Body("TokenIssuerBody"),
    "reserveEffect": Body("EffectBody"),
    "confirmEffect": Body("EffectBody"),
    "releaseEffect": Body("EffectBody"),
    "reconcileEffect": Body("EffectBody"),
}


class Unwritable(Exception):
    """The contract holds a route, a body or an answer the generator cannot name or write, or a name names nothing of the contract."""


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


Schema = dict[str, object]
"""A field, or the fields of an object, as the contract shows it."""


class Read(NamedTuple):
    """One field of a shape in one SDK: its name, its type, the expression that reads it from `fields`, and the contract's words for it."""

    name: str
    type: str
    read: str
    words: str


class Made(NamedTuple):
    """One shape of the contract's answers, ready to write: what the SDKs say of it, its fields and where the contract answers it."""

    shape: Shape
    fields: dict[str, Schema]
    says: str


def camel(name: str) -> str:
    """`wall_root` as `wallRoot`."""
    first, *rest = name.split("_")
    return first + "".join(each[:1].upper() + each[1:] for each in rest)


def snake(name: str) -> str:
    """`signingKeyId` as `signing_key_id`."""
    return "".join(f"_{char.lower()}" if char.isupper() else char for char in name).removeprefix("_")


def upper(name: str) -> str:
    """`depends_on` as `DependsOn`."""
    made = camel(name)
    return made[:1].upper() + made[1:]


def typescript_reader(name: str) -> str:
    return f"{name[:1].lower()}{name[1:]}Of"


def python_reader(name: str) -> str:
    return f"{snake(name)}_of"


def object_of(value: object, where: str) -> Schema:
    if not isinstance(value, dict):
        raise Unwritable(f"{where} is not an object of docs/contract.json")
    return value


def fields_in(schema: Schema, where: str) -> dict[str, Schema]:
    """The fields of an object's schema, each a schema."""
    return {str(name): object_of(each, f"{where}.{name}") for name, each in schema.items()}


def kind_of(schema: Schema, where: str) -> str:
    kind = schema.get("type")
    if not isinstance(kind, str):
        raise Unwritable(f"{where}: the contract names no type")
    return kind


def words_of(schema: Schema) -> str:
    """The words the contract gives a field, those of its elements for a list of plain values, or none."""
    for key in ("holds", "says", "counts", "names"):
        words = schema.get(key)
        if isinstance(words, str):
            if '"""' in words or words.endswith('"') or "\\" in words or "*/" in words:
                raise Unwritable(f"the words {words!r} cannot be written as a comment")
            return words
    inner = schema.get("of")
    return words_of(inner) if isinstance(inner, dict) else ""


def nested_of(schema: Schema, where: str) -> dict[str, Schema] | None:
    """The fields of the object a field holds, or of each object of the list it holds; none for any other field."""
    kind = kind_of(schema, where)
    if kind == "list":
        return nested_of(object_of(schema.get("of"), where), where)
    return fields_in(object_of(schema.get("fields"), where), where) if kind == "object" else None


def identity(fields: dict[str, Schema]) -> str:
    return json.dumps(fields, sort_keys=True)


def walk(place: str, fields: dict[str, Schema], places: dict[str, dict[str, Schema]]) -> None:
    """Puts the object at `place`, and every object its fields lead to, in `places`."""
    places[place] = fields
    for name, schema in fields.items():
        nested = nested_of(schema, f"{place}.{name}")
        if nested is not None:
            walk(f"{place}.{name}", nested, places)


class Answers:
    """Every shape of the contract's answers, each once, a shape after the shapes it holds; two objects of one schema are one shape."""

    def __init__(self, text: str) -> None:
        self.made: list[Made] = []
        self._named: dict[str, Shape] = {}
        places: dict[str, dict[str, Schema]] = {}
        says: dict[str, list[str]] = {}
        roots: list[str] = []
        names = {f"{each.method} {each.path}": each.typescript for each in named_routes(text)}
        for route in json.loads(text)["routes"]:
            key = f"{route['method']} {route['path']}"
            for part, place in (("answer", names[key]), ("page", f"{names[key]}.page")):
                shown = route.get(part)
                # A route that shows no answer, or shows it in words, has no schema: no reader is made for it.
                if not isinstance(shown, dict):
                    continue
                fields = fields_in(object_of(shown["fields"], key) if shown.get("type") == "object" else shown, key)
                walk(place, fields, places)
                roots.append(place)
                says.setdefault(identity(fields), []).append(f"`{key}`" if part == "answer" else f"a page of `{key}`")
        for place, shape in SHAPES.items():
            if place not in places:
                raise Unwritable(f"{place}: routes.py names a shape there and the contract holds none")
            held = self._named.setdefault(identity(places[place]), shape)
            if held is not shape:
                raise Unwritable(f"{place}: the shape is {held.name} already")
        for place in roots:
            self._make(place, places[place], says, upper(place.replace(".", "_")) + "Answer", "")
        taken = [name for each in self.made for name in (each.shape.name, *(case.python for case in each.shape.cases))]
        for name in taken:
            if taken.count(name) > 1:
                raise Unwritable(f"two shapes are named {name}")

    def _make(self, place: str, fields: dict[str, Schema], says: dict[str, list[str]], name: str, within: str) -> None:
        """Makes the shape at `place`, named `name` when SHAPES names none there, after the shapes it holds."""
        key = identity(fields)
        shape = self._named.setdefault(key, Shape(name))
        if any(each.shape is shape for each in self.made):
            return
        for field, schema in fields.items():
            nested = nested_of(schema, f"{place}.{field}")
            if nested is not None:
                part = "One of" if kind_of(schema, place) == "list" else "The"
                self._make(f"{place}.{field}", nested, says, shape.name + upper(field), f"{part} `{field}` of `{shape.name}`.")
        for said in (shape.order, shape.typescript, shape.python, shape.reads, shape.words, shape.absent, shape.older, *(case.fields for case in shape.cases)):
            for field in said:
                if field not in fields:
                    raise Unwritable(f"{place}: routes.py names the field {field} of {shape.name} and the contract holds none")
        answers = says.get(key)
        self.made.append(Made(shape, fields, within if answers is None else f"The answer of {', '.join(answers)}."))

    def shape_of(self, fields: dict[str, Schema]) -> Shape:
        return self._named[identity(fields)]


def size_of(words: str) -> str | None:
    """The width, by its name in both SDKs, of the bytes the contract's words say a field holds; none when they say no width."""
    if "64 bytes" in words:
        return "SIGNATURE_BYTES"
    if "32 public bytes" in words:
        return "KEY_BYTES"
    return "HASH_BYTES" if "32 bytes" in words else None


def is_whole(shape: Shape, field: str, words: str) -> bool:
    """Whether a whole number is read as 64 bits, exactly: a time in microseconds, an amount in minor units, or one SHAPES says."""
    how = shape.reads.get(field)
    return how == "whole" or (how != "number" and ("microseconds" in words or "minor units" in words))


def present(made: Made, field: str, answers: Answers) -> tuple[Read, Read]:
    """How the field is read when the answer holds it and it is not null: in TypeScript, then in Python."""
    shape, schema = made.shape, made.fields[field]
    where, name = f"{shape.name}.{field}", json.dumps(field)
    kind, words, how = kind_of(schema, where), words_of(schema), shape.reads.get(field)
    named = shape.typescript.get(field, camel(field))
    held = shape.python.get(field, snake(field))
    held = f"{held}_" if keyword.iskeyword(held) else held

    def both(typescript_type: str, typescript_read: str, python_type: str, python_read: str) -> tuple[Read, Read]:
        return Read(named, typescript_type, typescript_read, words), Read(held, python_type, python_read, words)

    closed = TARGET if how == "target" else shape.words.get(field)
    if shape.fact and field == "value":
        number = json.dumps("value_type" if "value_type" in made.fields else "valueType")
        return both("FactValue", f"factOf(fields, {number}, {name})", "FactValue", f"fact_of(fields, {number}, {name})")
    if field == "stance" and kind == "integer":
        return both("Stance", f"stanceIn(fields, {name})", "Stance", f"stance_in(fields, {name})")
    if closed is not None:
        listed = ", ".join(json.dumps(each) for each in closed)
        union, literal = ("Target", "Target") if how == "target" else (" | ".join(json.dumps(each) for each in closed), f"Literal[{listed}]")
        comma = "," if len(closed) == 1 else ""
        said = f"word_of(fields, {name}, ({listed}{comma}))"
        if schema.get("nullable") is True:
            said = f"cast({literal}, {said})"
        return both(union, f"wordOf(fields, {name}, [{listed}] as const)", literal, said)
    if how == "code":
        return both("string", f"codeOf(fields, {name})", "str", f"code_of(fields, {name})")
    if how == "cursor":
        return both("string | null", f"cursorOf(fields, {name})", "str | None", f"cursor_of(fields, {name})")
    if how == "secret":
        return both("SecretKey", f"secretOf(fields, {name})", "SecretKey", f"secret_of(fields, {name})")
    if kind == "id" or how == "id":
        return both("Id", f"idOf(fields, {name})", "Id", f"id_of(fields, {name})")
    if kind == "flag":
        return both("boolean", f"fields.boolean({name})", "bool", f"fields.boolean({name})")
    if kind == "text":
        return both("string", f"fields.text({name})", "str", f"fields.text({name})")
    if kind in ("integer", "number"):
        whole = is_whole(shape, field, words)
        return both("bigint" if whole else "number", f"fields.{'whole' if whole else 'number'}({name})", "int", f"fields.number({name})")
    if kind == "json":
        return both("Json", f"fields.object({name}).toJson()", "object", f"fields.object({name}).to_json()")
    if kind == "base64":
        size = size_of(words)
        if size is None:
            return both("Uint8Array", f"bytesOf(fields, {name})", "bytes", f"bytes_of(fields, {name})")
        return both("Uint8Array", f"sizedOf(fields, {name}, {size})", "bytes", f"sized_of(fields, {name}, {size})")
    nested = nested_of(schema, where)
    if nested is not None:
        inner = answers.shape_of(nested).name
        if kind == "object":
            return both(inner, f"{typescript_reader(inner)}(fields.object({name}))", inner, f"{python_reader(inner)}(fields.object({name}))")
        each = f"tuple({python_reader(inner)}(each) for each in fields.entries({name}))"
        return both(f"readonly {inner}[]", f"fields.list({name}).map((each) => {typescript_reader(inner)}(each))", f"tuple[{inner}, ...]", each)
    element = kind_of(object_of(schema.get("of"), where), where) if kind == "list" else kind
    if element == "id":
        return both("readonly Id[]", f"idsOf(fields, {name})", "tuple[Id, ...]", f"ids_of(fields, {name})")
    if element == "text":
        return both("readonly string[]", f"fields.texts({name})", "tuple[str, ...]", f"tuple(fields.texts({name}))")
    size = size_of(words)
    if element == "base64" and size is not None:
        return both("readonly Uint8Array[]", f"siblingsOf(fields, {name}, {size})", "tuple[bytes, ...]", f"siblings_of(fields, {name}, {size})")
    raise Unwritable(f"{where}: the generator reads no {kind} of {element}")


def reads_of(made: Made, field: str, answers: Answers) -> tuple[Read, Read]:
    """How the field is read: one the answer leaves out, or holds as null, is null in TypeScript and None in Python."""
    shape, schema = made.shape, made.fields[field]
    script, held = present(made, field, answers)
    name = json.dumps(field)
    absent = shape.absent.get(field)
    if absent is not None:
        return (
            Read(absent.field, absent.union, f'fields.has({name}) ? {script.read} : {{ case: "none" }}', script.words),
            Read(absent.field, absent.union, f"{held.read} if fields.has({name}) else {absent.python}()", held.words),
        )
    unnamed = "null from a front of an older contract, which does not name it"
    older = f"{script.words}; {unnamed}" if script.words else unnamed
    words = older if field in shape.older else script.words
    if schema.get("nullable") is True and field in shape.older:
        return (
            Read(script.name, f"{script.type} | null", f"!fields.has({name}) || fields.isNull({name}) ? null : {script.read}", words),
            Read(held.name, f"{held.type} | None", f"None if not fields.has({name}) or fields.is_null({name}) else {held.read}", words),
        )
    if schema.get("optional") is True or field in shape.older:
        return (
            Read(script.name, f"{script.type} | null", f"fields.has({name}) ? {script.read} : null", words),
            Read(held.name, f"{held.type} | None", f"{held.read} if fields.has({name}) else None", words),
        )
    if schema.get("nullable") is True:
        return (
            Read(script.name, f"{script.type} | null", f"fields.isNull({name}) ? null : {script.read}", script.words),
            Read(held.name, f"{held.type} | None", f"None if fields.is_null({name}) else {held.read}", held.words),
        )
    return script, held


def case_read(made: Made, case: Case, field: str, answers: Answers) -> tuple[Read, Read]:
    """How one alternative reads the field: one it always holds is never null in it, so an answer that lacks it is refused."""
    return present(made, field, answers) if field in case.held else reads_of(made, field, answers)


def fields_held(made: Made, in_python: bool) -> list[str]:
    """The contract's fields the type holds, in its order. A fact's type number is held in its value; Python's class keeps it beside the value where SHAPES says."""
    order = [*made.shape.order, *(each for each in made.fields if each not in made.shape.order)]
    if made.shape.fact and not (in_python and made.shape.typed):
        return [each for each in order if each not in ("value_type", "valueType")]
    return order


def key_texts(made: Made) -> tuple[list[Read], list[Read]]:
    """The text beside a secret key, which the answer shows once: the caller takes it to save it, and the parsed key holds none. In TypeScript, then in Python."""
    words = "the secret's text, to be taken once and saved: nothing here holds it after"
    names = [json.dumps(field) for field in made.fields if made.shape.reads.get(field) == "secret"]
    return (
        [Read("text", "ShownOnce", f"shownOnceOf(fields, {name})", words) for name in names],
        [Read("text", "ShownOnce", f"shown_once_of(fields, {name})", words) for name in names],
    )


def called(names: tuple[str, ...], body: str, after: str) -> str:
    """Which of `names` the text holds followed by `after`, as an import lists them."""
    return ", ".join(name for name in names if f"{name}{after}" in body)


def typescript_object(reads: list[Read], tag: str, indent: str) -> list[str]:
    lines = [f'{indent}  case: "{tag}",'] if tag else []
    return ["{", *lines, *(f"{indent}  {each.name}: {each.read}," for each in reads), f"{indent}}};"]


def typescript_members(reads: list[Read], tag: str, indent: str) -> list[str]:
    lines = [f'{indent}readonly case: "{tag}";'] if tag else []
    for each in reads:
        if each.words:
            lines.append(f"{indent}/** {each.words} */")
        lines.append(f"{indent}readonly {each.name}: {each.type};")
    return lines


def typescript_union(made: Made, answers: Answers) -> list[str]:
    """A shape whose alternatives are told apart by a field: a union of cases, and its reader."""
    shape = made.shape
    held = [(case, [case_read(made, case, field, answers)[0] for field in case.fields]) for case in shape.cases]
    lines = [f"/** {made.says} */", f"export type {shape.name} ="]
    for case, reads in held:
        lines += ["  | {", *typescript_members(reads, case.typescript, "      "), "    }"]
    lines[-1] += ";"
    values = ", ".join(json.dumps(case.value) for case in shape.cases)
    flag = all(isinstance(case.value, bool) for case in shape.cases)
    said = f"fields.boolean({json.dumps(shape.by)})" if flag else f"wordOf(fields, {json.dumps(shape.by)}, [{values}])"
    lines += ["", f"export function {typescript_reader(shape.name)}(fields: Fields): {shape.name} {{", f"  switch ({said}) {{"]
    for case, reads in held:
        first, *rest = typescript_object(reads, case.typescript, "      ")
        lines += [f"    case {json.dumps(case.value)}:", f"      return {first}", *rest]
    return [*lines, "  }", "}", ""]


def typescript_answers(text: str) -> str:
    """The text of sdk/typescript/src/answers.ts."""
    answers = Answers(text)
    lines: list[str] = []
    for made in answers.made:
        shape = made.shape
        if shape.cases:
            lines += typescript_union(made, answers)
            continue
        for field, absent in shape.absent.items():
            lines.append(f"/** The `{absent.field}` of `{shape.name}`: none, or the one the answer holds. */")
            lines += [f'export type {absent.union} = {{ readonly case: "none" }} | {present(made, field, answers)[0].type};', ""]
        reads = [*(reads_of(made, field, answers)[0] for field in fields_held(made, False)), *key_texts(made)[0]]
        lines += [f"/** {made.says} */", f"export interface {shape.name} {{", *typescript_members(reads, shape.tag, "  "), "}", ""]
        first, *rest = typescript_object(reads, shape.tag, "  ")
        lines += [f"export function {typescript_reader(shape.name)}(fields: Fields): {shape.name} {{", f"  return {first}", *rest, "}", ""]
    body = "\n".join(lines)
    readers = called(("bytesOf", "codeOf", "cursorOf", "factOf", "idOf", "idsOf", "secretOf", "shownOnceOf", "siblingsOf", "sizedOf", "stanceIn", "wordOf"), body, "(fields, ")
    sizes = called(("HASH_BYTES", "KEY_BYTES", "SIGNATURE_BYTES"), body, ")")
    head = [
        f"// {MADE}",
        "// Written again by: python3 sdk/python/scripts/routes.py typescript-answers > sdk/typescript/src/answers.ts",
        "// Every answer the contract shows a schema of: its type and its reader. A field that is absent, of another type or malformed is a",
        "// `WireError` naming it; a field the contract says is left out or null is null.",
        "",
        f'import {{ {readers} }} from "./answer_reads.js";',
        'import type { Target } from "./bodies.js";',
        'import type { FactValue, Stance } from "./fact.js";',
        'import type { Id } from "./id.js";',
        f'import type {{ Fields{", Json" if ": Json" in body else ""} }} from "./json.js";',
        'import type { SecretKey, ShownOnce } from "./secretkey.js";',
        f'import {{ {sizes} }} from "./sizes.js";',
        "",
    ]
    return "\n".join([*head, body])


def python_class(name: str, base: str, says: str, reads: list[Read]) -> list[str]:
    lines = ["@dataclass(frozen=True)", f"class {name}{f'({base})' if base else ''}:", f'    """{says}"""']
    if reads:
        lines.append("")
    for each in reads:
        lines.append(f"    {each.name}: {each.type}")
        if each.words:
            lines.append(f'    """{each.words}"""')
    return [*lines, "", ""]


def python_call(name: str, reads: list[Read], indent: str) -> list[str]:
    return [f"{indent}return {name}(", *(f"{indent}    {each.name}={each.read}," for each in reads), f"{indent})"]


def python_union(made: Made, answers: Answers) -> list[str]:
    """A shape whose alternatives are told apart by a field: a class for each, their union and its reader."""
    shape = made.shape
    held = [(case, [case_read(made, case, field, answers)[1] for field in case.fields]) for case in shape.cases]
    lines: list[str] = []
    for case, reads in held:
        lines += python_class(case.python, "", f"`{shape.name}` whose `{shape.by}` is {json.dumps(case.value)}.", reads)
    lines += [f"{shape.name} = {' | '.join(case.python for case in shape.cases)}", f'"""{made.says}"""', "", ""]
    values = ", ".join(json.dumps(case.value) for case in shape.cases)
    flag = all(isinstance(case.value, bool) for case in shape.cases)
    said = f"fields.boolean({json.dumps(shape.by)})" if flag else f"word_of(fields, {json.dumps(shape.by)}, ({values}))"
    lines += [f"def {python_reader(shape.name)}(fields: Fields) -> {shape.name}:", f"    said = {said}"]
    for case, reads in held[:-1]:
        lines += [f"    if said {f'is {case.value}' if flag else f'== {json.dumps(case.value)}'}:", *python_call(case.python, reads, "        ")]
    last, reads = held[-1]
    return [*lines, *python_call(last.python, reads, "    "), "", ""]


def python_answers(text: str) -> str:
    """The text of sdk/python/src/sysregister/answers.py."""
    answers = Answers(text)
    lines: list[str] = []
    names: list[str] = []
    made_before: dict[str, Made] = {}
    for made in answers.made:
        shape = made.shape
        names += [*(case.python for case in shape.cases), shape.name, python_reader(shape.name)]
        if shape.cases:
            lines += python_union(made, answers)
            continue
        for field, absent in shape.absent.items():
            lines += python_class(absent.python, "", f"`{shape.name}` holds no `{field}`.", [])
            lines += [f"{absent.union} = {absent.python} | {present(made, field, answers)[1].type}", "", ""]
            names += [absent.python, absent.union]
        if shape.base and shape.base not in made_before:
            raise Unwritable(f"{shape.name} extends {shape.base}, which is not made before it")
        inherited = fields_held(made_before[shape.base], True) if shape.base else []
        reads = {field: reads_of(made, field, answers)[1] for field in fields_held(made, True)}
        texts = key_texts(made)[1]
        lines += python_class(shape.name, shape.base, made.says, [*(read for field, read in reads.items() if field not in inherited), *texts])
        lines += [f"def {python_reader(shape.name)}(fields: Fields) -> {shape.name}:", *python_call(shape.name, [*reads.values(), *texts], "    "), "", ""]
        made_before[shape.name] = made
    body = "\n".join(lines).rstrip("\n") + "\n"
    readers = called(("bytes_of", "code_of", "cursor_of", "fact_of", "id_of", "ids_of", "secret_of", "shown_once_of", "siblings_of", "sized_of", "stance_in", "word_of"), body, "(fields, ")
    sizes = called(("HASH_BYTES", "KEY_BYTES", "SIGNATURE_BYTES"), body, ")")
    head = [
        f'"""{MADE}',
        "",
        "Written again by: python3 sdk/python/scripts/routes.py python-answers > sdk/python/src/sysregister/answers.py",
        "Every answer the contract shows a schema of: its type and its reader. A field that is absent, of another type or malformed is a",
        "`WireError` naming it; a field the contract says is left out or null is None.",
        '"""',
        "",
        "from __future__ import annotations",
        "",
        "from dataclasses import dataclass",
        f"from typing import {'cast, Literal' if 'cast(' in body else 'Literal'}",
        "",
        f"from ._answer_reads import {readers}",
        f"from ._sizes import {sizes}",
        "from .bodies import Target",
        "from .fact import FactValue, Stance",
        "from .fields import Fields",
        "from .ids import Id",
        "from .secretkey import SecretKey, ShownOnce",
        "",
        "__all__ = [",
        *(f"    {json.dumps(each)}," for each in names),
        "]",
        "",
        "",
    ]
    return "\n".join(head) + "\n" + body


class MadeBody(NamedTuple):
    """One type of a request body, ready to write: its fields as the contract shows them, the closed words of some and the ones always sent."""

    name: str
    fields: dict[str, Schema]
    words: dict[str, Words]
    always: tuple[str, ...]
    says: str


class MadeForms(NamedTuple):
    """A route's body the contract shows more than one form of, ready to write: the union of its forms' types."""

    name: str
    forms: tuple[str, ...]
    says: str


class Bodies:
    """Every request body of the contract, each after the objects it holds; two objects of one schema are one type."""

    def __init__(self, text: str) -> None:
        self.made: list[MadeBody | MadeForms] = []
        self._written: dict[str, str] = {}
        self._objects: dict[str, Body] = {}
        contract = object_of(json.loads(text), "the contract")
        places: dict[str, dict[str, Schema]] = {}
        proof = fields_in(object_of(contract.get("proof"), "proof"), "proof")
        walk("proof", proof, places)
        self._objects[identity(proof)] = BODIES["proof"]
        roots: list[str] = []
        forms: dict[str, list[str]] = {}
        said: dict[str, list[str]] = {}
        for named, route in zip(named_routes(text), json.loads(text)["routes"], strict=True):
            key, shown = f"{named.method} {named.path}", route.get("body")
            # A route that takes no body, or shows it in words, has no schema: no type is made for it.
            if not isinstance(shown, dict):
                continue
            alternatives = shown.get("one_of")
            if isinstance(alternatives, list):
                forms[named.typescript] = [f"{named.typescript}.{number}" for number in range(len(alternatives))]
                bodies = dict(zip(forms[named.typescript], alternatives, strict=True))
            else:
                bodies = {named.typescript: shown}
            for place, schema in bodies.items():
                walk(place, fields_in(object_of(schema, key), key), places)
                roots.append(place)
            for place in {named.typescript: shown, **bodies}:
                said.setdefault(self._body(place).name, []).append(f"`{key}`")
        for place, body in BODIES.items():
            if place not in places and place not in forms:
                raise Unwritable(f"{place}: routes.py names a body there and the contract holds none")
            if place in places and place not in roots and self._objects.setdefault(identity(places[place]), body) is not body:
                raise Unwritable(f"{place}: the object is {self._objects[identity(places[place])].name} already")
        self._sent_as: dict[str, list[str]] = {}
        for place, fields in places.items():
            if place not in roots and place != "proof":
                named_as = self._sent_as.setdefault(identity(fields), [])
                field = place.rsplit(".", 1)[1]
                if field not in named_as:
                    named_as.append(field)
        self._object("proof", proof)
        for place in roots:
            body = self._body(place)
            form = f"One form of the body of {said[body.name][0]}." if any(place in each for each in forms.values()) else f"The body of {', '.join(said[body.name])}."
            self._make(place, places[place], body, form)
        for place, each in forms.items():
            name = self._body(place).name
            self._take(name, place)
            self.made.append(MadeForms(name, tuple(self._body(form).name for form in each), f"The body of {', '.join(said[name])}: one of its forms."))

    def _body(self, place: str) -> Body:
        """What the SDKs say of the body at `place`; one BODIES does not name is named by its place."""
        return BODIES[place] if place in BODIES else Body(upper(place.replace(".", "_")) + "Body")

    def _take(self, name: str, schema: str) -> bool:
        """Takes `name` for `schema`; false when that schema holds it already, refused when another does."""
        if name in self._written:
            if self._written[name] != schema:
                raise Unwritable(f"two bodies are named {name}")
            return False
        self._written[name] = schema
        return True

    def _object(self, place: str, fields: dict[str, Schema]) -> None:
        """Makes an object the bodies hold, once for its schema."""
        key = identity(fields)
        body = self._objects.setdefault(key, self._body(place))
        sent = f"Sent as {', '.join(f'`{field}`' for field in self._sent_as[key])}." if key in self._sent_as else ""
        self._make(place, fields, body, sent)

    def _make(self, place: str, fields: dict[str, Schema], body: Body, says: str) -> None:
        """Makes the type of the object at `place`, after the objects it holds."""
        if not self._take(body.name, identity(fields)):
            return
        for field, schema in fields.items():
            if not field.isidentifier() or keyword.iskeyword(field):
                raise Unwritable(f"{place}.{field}: the field's name is none a type of both SDKs holds")
            nested = nested_of(schema, f"{place}.{field}")
            if nested is not None:
                self._object(f"{place}.{field}", nested)
        for field, closed in body.words.items():
            if field not in fields:
                raise Unwritable(f"{place}: routes.py names the field {field} of {body.name} and the contract holds none")
            for word in closed.words:
                if word not in words_of(fields[field]):
                    raise Unwritable(f"{place}.{field}: routes.py names the word {word} and the contract's words for the field do not")
        self.made.append(MadeBody(body.name, fields, body.words, (), " ".join(each for each in (says, body.says) if each)))
        for always in body.always:
            for field in always.fields:
                if field not in fields or not left_out(fields[field]):
                    raise Unwritable(f"{place}: {always.name} always sends {field}, which the contract does not say {body.name} may leave out")
            self._take(always.name, always.name)
            listed = " and ".join(f"`{field}`" for field in always.fields)
            self.made.append(MadeBody(always.name, fields, body.words, always.fields, f"`{body.name}` with its {listed}, always sent."))

    def types_of(self, schema: Schema, where: str) -> tuple[str, str]:
        """The type of a field's value as it is sent: in TypeScript, then in Python."""
        kind = kind_of(schema, where)
        if kind in ("id", "text", "base64"):
            return "string", "str"
        if kind == "integer":
            return "number", "int"
        if kind == "flag":
            return "boolean", "bool"
        if kind == "object":
            name = self._objects[identity(fields_in(object_of(schema.get("fields"), where), where))].name
            return name, name
        if kind == "list":
            script, held = self.types_of(object_of(schema.get("of"), where), where)
            return f"readonly {script}[]", f"list[{held}]"
        raise Unwritable(f"{where}: the generator writes no {kind} in a body")


def left_out(schema: Schema) -> bool:
    """Whether a sender may leave the field out: the contract says so, or reads a null as its absence, and the SDKs send no null."""
    return schema.get("optional") is True or schema.get("nullable") is True


def typescript_bodies(text: str) -> str:
    """The text of sdk/typescript/src/bodies.ts."""
    bodies = Bodies(text)
    lines = [
        f"// {MADE}",
        "// Written again by: python3 sdk/python/scripts/routes.py typescript-bodies > sdk/typescript/src/bodies.ts",
        "// Every request body the contract shows a schema of. A field the contract lets a sender leave out is left out, never sent as null.",
        "",
    ]
    for closed in WORDS:
        lines += [f"/** {closed.says} */", f"export type {closed.name} = {' | '.join(json.dumps(word) for word in closed.words)};", ""]
    for made in bodies.made:
        lines.append(f"/** {made.says} */")
        if isinstance(made, MadeForms):
            lines += [f"export type {made.name} = {' | '.join(made.forms)};", ""]
            continue
        if not made.fields:
            lines += [f"export type {made.name} = {{ readonly [name: string]: never }};", ""]
            continue
        lines.append(f"export interface {made.name} {{")
        for field, schema in made.fields.items():
            if words_of(schema):
                lines.append(f"  /** {words_of(schema)} */")
            mark = "?" if left_out(schema) and field not in made.always else ""
            held = made.words[field].name if field in made.words else bodies.types_of(schema, f"{made.name}.{field}")[0]
            lines.append(f"  readonly {field}{mark}: {held};")
        lines += ["}", ""]
    return "\n".join(lines)


def python_bodies(text: str) -> str:
    """The text of sdk/python/src/sysregister/bodies.py."""
    bodies = Bodies(text)
    lines: list[str] = []
    for closed in WORDS:
        lines += [f"{closed.name} = Literal[{', '.join(json.dumps(word) for word in closed.words)}]", f'"""{closed.says}"""', ""]
    for made in bodies.made:
        if isinstance(made, MadeForms):
            lines += ["", f"{made.name} = {' | '.join(made.forms)}", f'"""{made.says}"""', ""]
            continue
        lines += ["", f"class {made.name}(TypedDict):", f'    """{made.says}"""', ""]
        for field, schema in made.fields.items():
            held = made.words[field].name if field in made.words else bodies.types_of(schema, f"{made.name}.{field}")[1]
            lines.append(f"    {field}: {f'NotRequired[{held}]' if left_out(schema) and field not in made.always else held}")
            if words_of(schema):
                lines.append(f'    """{words_of(schema)}"""')
        if made.fields:
            lines.append("")
    head = [
        f'"""{MADE}',
        "",
        "Written again by: python3 sdk/python/scripts/routes.py python-bodies > sdk/python/src/sysregister/bodies.py",
        "Every request body the contract shows a schema of. A field the contract lets a sender leave out is left out, never sent as null.",
        '"""',
        "",
        "from typing import Literal, NotRequired, TypedDict",
        "",
        "__all__ = [",
        *(f"    {json.dumps(each.name)}," for each in (*WORDS, *bodies.made)),
        "]",
        "",
    ]
    return "\n".join([*head, *lines]).rstrip("\n") + "\n"


def body_faults() -> list[str]:
    """Each committed file of request bodies that is not the text the contract makes, or the reason none can be made."""
    try:
        text = CONTRACT.read_text(encoding="utf-8")
        made = ((TYPESCRIPT_BODIES, typescript_bodies(text)), (PYTHON_BODIES, python_bodies(text)))
    except (Unwritable, ValueError) as refused:
        return [f"the SDKs' request bodies cannot be made: {refused}"]
    return [
        f"{path.relative_to(ROOT)} is not the request bodies docs/contract.json makes (sdk/python/scripts/routes.py)"
        for path, written in made
        if not path.is_file() or path.read_text(encoding="utf-8") != written
    ]


def answer_faults() -> list[str]:
    """Each committed file of answers that is not the text the contract makes, or the reason none can be made."""
    try:
        text = CONTRACT.read_text(encoding="utf-8")
        made = ((TYPESCRIPT_ANSWERS, typescript_answers(text)), (PYTHON_ANSWERS, python_answers(text)))
    except (Unwritable, ValueError) as refused:
        return [f"the SDKs' answers cannot be made: {refused}"]
    return [
        f"{path.relative_to(ROOT)} is not the answers docs/contract.json makes (sdk/python/scripts/routes.py)"
        for path, written in made
        if not path.is_file() or path.read_text(encoding="utf-8") != written
    ]


def faults() -> list[str]:
    """Each committed file that is not the text the contract makes, or the reason it cannot be made."""
    return route_faults() + body_faults() + answer_faults()


def route_faults() -> list[str]:
    """Each committed route table that is not the text the contract makes, or the reason no table can be made."""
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
    if arguments == ["typescript-bodies"]:
        sys.stdout.write(typescript_bodies(CONTRACT.read_text(encoding="utf-8")))
        return 0
    if arguments == ["python-bodies"]:
        sys.stdout.write(python_bodies(CONTRACT.read_text(encoding="utf-8")))
        return 0
    if arguments == ["typescript-answers"]:
        sys.stdout.write(typescript_answers(CONTRACT.read_text(encoding="utf-8")))
        return 0
    if arguments == ["python-answers"]:
        sys.stdout.write(python_answers(CONTRACT.read_text(encoding="utf-8")))
        return 0
    checks = {("check",): faults, ("check", "routes"): route_faults, ("check", "bodies"): body_faults, ("check", "answers"): answer_faults}
    if tuple(arguments) in checks:
        found = checks[tuple(arguments)]()
        for fault in found:
            print(fault, file=sys.stderr)
        return 1 if found else 0
    print("usage: routes.py typescript | python | typescript-bodies | python-bodies | typescript-answers | python-answers | check [routes | bodies | answers]", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
