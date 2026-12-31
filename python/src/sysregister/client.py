"""The typed client: one function per front route the developer API uses (ADR 0005 section 5; crates/front/src/route.rs).

A signed route takes the `Signer` that signs it as claim.rs signs: no bearer token, no second proof path. An answer the contract shows a
schema of is read by its reader in `answers`, made from the contract; the others are read by their fields. A refusal is a `SregRefusal`
and an answer that is not the contract's is a `WireError`.
"""

from __future__ import annotations

import json
import os
import time
from collections.abc import Sequence
from dataclasses import dataclass

import httpx

from . import __version__
from ._definition_words import AtomWord
from ._http import CONTENT_TYPE, GATEWAY_STATUSES, JSON_MEDIA, OK, ORIGIN, RETRY_AFTER, UNAVAILABLE, USER_AGENT_HEADER
from ._limits import COLD_START_DEFAULT_MS, MILLIS_PER_SECOND, WAKE_FIRST_WAIT_MS, WAKE_HINT_MOST_SECONDS, WAKE_HINT_SECONDS
from .answers import (
    ActRefused,
    ActRepeated,
    ActsList,
    ActUnproven,
    DeployAnswer,
    EffectAnswerBody,
    ExportMade,
    Home as Home,
    KindDeclaring,
    KindUnits,
    NamedUnit,
    NodeMembers,
    OrganizationKinds,
    Page,
    PlaceAnswer as PlaceAnswer,
    ReadinessRun,
    ReadinessRuns,
    SignedHead,
    SignInAnswer,
    TransactionOutcome,
    UnitVersions,
    Verified,
    Webhook,
    Webhooks,
    act_answer_of,
    acts_list_of,
    deploy_answer_of,
    effect_answer_body_of,
    export_made_of,
    kind_declaring_of,
    kind_units_of,
    named_unit_of,
    node_members_of,
    organization_kinds_of,
    page_of,
    place_answer_of,
    readiness_run_of,
    readiness_runs_of,
    sign_in_answer_of,
    signed_head_of,
    transaction_outcome_of,
    unit_versions_of,
    verified_of,
    webhook_of,
    webhooks_of,
)
from .bodies import (
    ActBody,
    BodyActBody,
    DeployBody,
    EffectBody,
    ExportBody,
    NamedActRequest,
    NamedReadRequest,
    ReadBody,
    ReadinessBody,
    SignInBody,
    VerifyBody,
    VerifySubject,
    WebhookBody,
)
from .body import body_hash
from .claim import Claim, CustomKey, NoCustomKey, Signer, sign_claim
from .command import Operation, SignedCommand, action_of
from .errors import (
    AtLine,
    CauseRefused,
    CauseRowsUnreadable,
    CauseUnproven,
    CauseWriterStopped,
    DefinitionsPlace,
    EngineRefused,
    FrontRefused,
    SregRefusal,
    SregTransportError,
    NoCause,
    NoPlace,
    RefusalCause,
    RefusalHistory,
    RefusalWords,
    Repeated,
    Unproven,
    WireError,
    checked_code,
)
from ._answer_reads import ids_of
from .fields import Fields, Json, parse_json
from .history import Replay, replay_of
from .ids import Id, issue_id, parse_id
from .key import Place
from .named import Translated, translated_of
from .octets import to_base64
from .ops import ActsFilter, acts_query, body_text, target_of
from .query import QUERY, query_hash
from .reads import UnitFacts, unit_facts_of
from .secretkey import SecretKey
from ._transport import BlockingTransport, Transport, blocking
from .wire import (
    ACTS,
    CONTRACT,
    DEPLOY,
    HEADS,
    KIND_DECLARING,
    KIND_QUERY,
    KINDS,
    NAMED_ACT,
    NAMED_UNIT,
    NODE_MEMBERS,
    OP_ACTS_OF,
    OP_ADD_READINESS_RUN,
    OP_ADD_WEBHOOK,
    OP_CONFIRM_EFFECT,
    OP_EXPORTS,
    OP_READINESS_RUNS,
    OP_RECONCILE_EFFECT,
    OP_RELEASE_EFFECT,
    OP_RESERVE_EFFECT,
    OP_VERIFY,
    OP_WEBHOOKS,
    OUTCOME,
    PLACE,
    PLATFORM,
    PROOF_HEADER,
    READS,
    REPLAY,
    SIGN_IN,
    UNIT_VERSIONS,
    UNITS_OF,
    Asked,
    Route,
    WallOperation,
    looked_hash,
    operation_hash,
    path_of,
    product_header,
    proof_body,
    query_value,
    read_hash,
    read_named_hash,
    read_numbered_hash,
    contract_version_held,
    request_hash,
    written_hash,
)

TIMEOUT_SECONDS = 30.0

USER_AGENT = f"sysregister-python/{__version__}"
"""The `user-agent` header of every request the SDK sends to the front, by which the front's telemetry names the client
(crates/serve/src/telemetry/client.rs): the SDK and the package's one version (`sysregister.__version__`)."""

KindClass = AtomWord
"""The class a kind of a wall is, as the kinds route names it (crates/front/src/kinds.rs `class_word`)."""


@dataclass(frozen=True)
class Applied:
    """An act the engine applied: its transaction, its time in microseconds, the units it made a version of and the units it started."""

    transaction: Id
    time: int
    units: tuple[Id, ...] = ()
    """A unit the applied act made a version of."""
    started: tuple[Id, ...] = ()
    """A unit the applied act started, so a start's id comes from the act's answer with no unit list read."""
    first: bool | None = None
    """True when this is the first answer to the act's ask, false for a replay; None from a front of an older contract, which names no marker."""


@dataclass(frozen=True)
class PlatformIds:
    """`GET /v1/platform`: the ids a portal names in its claims on the platform wall."""

    wall: Id
    origin: Id
    agent: Id
    action: Id
    key: Id


@dataclass(frozen=True)
class _Sent:
    status: int
    fields: Fields


def cause_of(fields: Fields) -> RefusalCause:
    """The cause the reply's `cause` object shows."""
    kind = fields.text("kind")
    match kind:
        case "refused":
            return CauseRefused(checked_code(fields.text("code"), fields.where))
        case "unproven":
            return CauseUnproven(checked_code(fields.text("code"), fields.where))
        case "writer_stopped":
            inner = cause_of(fields.object("cause")) if fields.has("cause") else NoCause()
            return CauseWriterStopped(checked_code(fields.text("code"), fields.where), inner)
        case "rows_unreadable":
            return CauseRowsUnreadable(tuple(checked_code(row.text("code"), row.where) for row in fields.entries("rows")))
    raise WireError(fields.where, f"cause {kind!r} is none the front names")


def refusal_of(sent: _Sent) -> SregRefusal:
    """The refusal a non-200 answer is: the code, the status, and for an act the engine decided, the transaction."""
    fields, status = sent.fields, sent.status
    if not fields.has("outcome"):
        words = RefusalWords(fields.text("says"), fields.text("next")) if fields.has("says") else None
        cause = cause_of(fields.object("cause")) if fields.has("cause") else NoCause()
        place: DefinitionsPlace = AtLine(fields.number("line"), fields.text("field")) if fields.has("line") else NoPlace()
        return SregRefusal(checked_code(fields.text("code"), fields.where), status, FrontRefused(), words, cause, place)
    outcome = fields.text("outcome")
    if outcome in ("refused", "repeated", "unproven"):
        first = fields.boolean("first") if fields.has("first") else None
        history = None
        if outcome == "repeated" and any(fields.has(name) for name in ("count", "firstTime", "lastTime", "actor")):
            history = RefusalHistory(
                fields.number("count") if fields.has("count") else None,
                fields.number("firstTime") if fields.has("firstTime") else None,
                fields.number("lastTime") if fields.has("lastTime") else None,
                parse_id(fields.text("actor")) if fields.has("actor") else None,
            )
        match act_answer_of(fields):
            case ActUnproven() as unproven:
                return SregRefusal(unproven.code, status, Unproven(), _said(unproven.says, unproven.next))
            case ActRefused() as refused:
                return SregRefusal(
                    refused.code,
                    status,
                    EngineRefused(refused.transaction, refused.time),
                    _said(refused.says, refused.next),
                    units=refused.units,
                    suggestions=refused.suggestions,
                    first=first,
                )
            case ActRepeated() as repeated:
                return SregRefusal(
                    repeated.code,
                    status,
                    Repeated(repeated.transaction, repeated.time),
                    _said(repeated.says, repeated.next),
                    units=repeated.units,
                    suggestions=repeated.suggestions,
                    first=first,
                    history=history,
                )
    raise WireError(fields.where, f"outcome {outcome!r} is none the front names")


def _said(says: str | None, next_step: str | None) -> RefusalWords | None:
    """The words an act's refusal carries; None for a code whose unit writes none."""
    return None if says is None or next_step is None else RefusalWords(says, next_step)


def _contract_answer(held: Json) -> bool:
    """Whether a JSON body is a refusal or an act answer, never a gateway's own page."""
    return isinstance(held, dict) and ("code" in held or "outcome" in held or "refused" in held)


def _applied(fields: Fields) -> Applied:
    outcome = fields.text("outcome")
    if outcome != "applied":
        raise WireError(fields.where, f"a 200 answer whose outcome is {outcome!r}, not applied")
    first = fields.boolean("first") if fields.has("first") else None
    return Applied(parse_id(fields.text("transaction")), fields.number("time"), ids_of(fields, "units"), ids_of(fields, "started"), first)


_COLD_START_VARIABLE = "SREG_COLD_START_MS"
"""The variable that names the whole wait for a paused product to wake, in milliseconds."""

COLD_START_MS = float(os.environ.get(_COLD_START_VARIABLE, COLD_START_DEFAULT_MS))


def wake_delay_seconds(status: int, _text: str, retry_after: str | None) -> float | None:
    """Seconds to wait before the one retry of a waking product's answer, or None when the answer is not the gate's wake answer."""
    if status == UNAVAILABLE and retry_after is not None:
        try:
            seconds = float(retry_after)
        except ValueError:
            return WAKE_HINT_SECONDS
        return min(seconds, WAKE_HINT_MOST_SECONDS) if seconds > 0 else WAKE_HINT_SECONDS
    return None


class FrontCalls:
    """Every call of the front at `base_url`, such as `http://127.0.0.1:8080`, over the transport given: the one place a request is built,
    signed and sent and its answer read, for the blocking client (`Front`) and the async one (`aio.AsyncFront`) alike."""

    def __init__(self, base_url: str, transport: Transport, cold_start_ms: float | None = None) -> None:
        self._base = base_url[:-1] if base_url.endswith("/") else base_url
        self._transport = transport
        self._cold_start_ms = cold_start_ms if cold_start_ms is not None else COLD_START_MS
        self._products: dict[Id, Id] = {}
        """The product of each wall a key's place named (`place`): a wall is of one product for good."""

    async def close(self) -> None:
        """Closes the connections this client holds."""
        await self._transport.close()

    async def wait(self, seconds: float) -> None:
        """Waits `seconds`, as this client's transport waits: the thread held, or the event loop given back."""
        await self._transport.wait(seconds)

    def path_of(self, route: Route, ids: dict[str, str]) -> str:
        """The path of `route` with `ids` filled in, under the product of the wall they name when a key's place named it."""
        for wall, product in self._products.items():
            if ids.get("wall") == wall:
                return path_of(route, {"product": product, **ids})
        return path_of(route, ids)

    async def _send(self, route: Route, target: str, headers: dict[str, str], body: str | None) -> _Sent:
        sent_headers = {CONTENT_TYPE: JSON_MEDIA, USER_AGENT_HEADER: USER_AGENT, **product_header(target), **headers}
        started = time.monotonic()
        step = 0
        while True:
            try:
                reply = await self._transport.request(route.method, f"{self._base}{target}", sent_headers, None if body is None else body.encode("utf-8"))
            except httpx.HTTPError as failure:
                raise SregTransportError(route.method, target, failure) from failure
            text = reply.text
            retry_after = reply.headers.get(RETRY_AFTER)
            hint = wake_delay_seconds(reply.status_code, text, retry_after)
            if hint is None:
                try:
                    held = parse_json(text)
                except WireError as failure:
                    if reply.status_code == OK:
                        raise
                    raise SregTransportError(route.method, target, failure, reply.status_code) from failure
                if reply.status_code in GATEWAY_STATUSES and not _contract_answer(held):
                    raise SregTransportError(route.method, target, RuntimeError("the body is not the contract's"), reply.status_code)
                return _Sent(reply.status_code, Fields(f"{route.method} {target}", held))
            elapsed = (time.monotonic() - started) * MILLIS_PER_SECOND
            if elapsed >= self._cold_start_ms:
                raise SregTransportError(route.method, target, RuntimeError(f"the product did not wake within {int(elapsed)} ms: the gate answered {reply.status_code}"), reply.status_code)
            remaining = self._cold_start_ms - elapsed
            hint_ms = hint * MILLIS_PER_SECOND
            backoff = min(WAKE_FIRST_WAIT_MS * (2 ** step), remaining)
            wait_ms = hint_ms if reply.status_code == UNAVAILABLE and retry_after is not None else max(backoff, hint_ms)
            step += 1
            await self._transport.wait(min(wait_ms, remaining) / MILLIS_PER_SECOND)

    async def _answered(self, route: Route, target: str, headers: dict[str, str], body: str | None) -> Fields:
        """A 200 answer's fields, or the refusal a non-200 answer is."""
        sent = await self._send(route, target, headers, body)
        if sent.status == OK:
            return sent.fields
        raise refusal_of(sent)

    async def _signed_get(self, route: Route, target: str, signer: Signer, digest: bytes) -> Fields:
        """A signed read of a wall by a GET: the proof of `digest` in the header, the answer's fields."""
        return await self._answered(route, target, {PROOF_HEADER: json.dumps(proof_body(signer.proof(digest)))}, None)

    async def sign_in(self, wall: Id, body: SignInBody, origin: str | None) -> SignInAnswer:
        """`POST /v1/walls/{wall}/sign-in`: the app user's sign-in, answered with the ids where the device key signs."""
        headers = {} if origin is None else {ORIGIN: origin}
        return sign_in_answer_of(await self._answered(SIGN_IN, self.path_of(SIGN_IN, {"wall": wall}), headers, json.dumps(body)))

    async def place(self, secret: SecretKey) -> PlaceAnswer:
        """`GET /v1/keys/{key}/place`: where the key signs, proven by the key.

        The claim names the wall the secret holds and the key's origin and id; its agent is the key's id, as the key does not know its
        agent yet (it is what this route answers).
        """
        agent_asked = secret.key_id
        claim = Claim(secret.wall, issue_id(), secret.origin, agent_asked, issue_id(), read_hash(Asked.PLACE, secret.key_id), NoCustomKey())
        header = json.dumps(proof_body(sign_claim(secret.key, secret.key_id, claim)))
        place = place_answer_of(await self._answered(PLACE, self.path_of(PLACE, {"key": secret.key_id}), {PROOF_HEADER: header}, None))
        # A front of contract 27 names no product: its walls are asked for by their own paths, as that contract has them.
        if place.product is not None:
            self._products[place.project.wall] = place.product
            if place.environment_wall is not None:
                self._products[place.environment_wall.wall] = place.product
        return place

    async def act_text(self, signer: Signer, text: str, operation: Operation | Sequence[Operation], idempotency_key: str | None = None) -> Applied:
        """`POST /v1/walls/{wall}/acts` for a body whose exact text is given: its hash signed by `signer` under the action of `operation`, the operation or mixed operations the body calls. With `idempotency_key`, the claim carries it as its custom key."""
        digest = body_hash(text)
        place: Place = signer.place
        custom = NoCustomKey() if idempotency_key is None else CustomKey(idempotency_key)
        claim = Claim(place.organization, issue_id(), place.origin, place.agent, action_of(operation), digest, custom)
        sent: BodyActBody = {"body": text, "hash": to_base64(digest), "proof": proof_body(sign_claim(signer.key, place.key_id, claim))}
        return _applied(await self._answered(ACTS, self.path_of(ACTS, {"wall": place.organization}), {}, json.dumps(sent)))

    async def act(self, organization: Id, command: SignedCommand) -> Applied:
        """`POST /v1/walls/{wall}/acts` for a signed command: the form an act that moves value takes, its claim carrying the custom key."""
        body: ActBody = {"command": to_base64(command.data)}
        return _applied(await self._answered(ACTS, self.path_of(ACTS, {"wall": organization}), {}, json.dumps(body)))

    async def kinds(self, signer: Signer) -> OrganizationKinds:
        """`GET /v1/walls/{wall}/kinds`: each kind version in force, with its class, body and declaring transaction."""
        wall = signer.place.organization
        return organization_kinds_of(await self._signed_get(KINDS, self.path_of(KINDS, {"wall": wall}), signer, read_hash(Asked.KINDS, wall)))

    async def kind_version(self, signer: Signer, name: str, class_name: KindClass) -> int | None:
        """The version in force of the kind `name` of the class `class_name`, or None when the wall holds none."""
        for each in (await self.kinds(signer)).kinds:
            if each.name == name and each.class_name == class_name:
                return each.version
        return None

    async def node_members(self, signer: Signer, node: Id) -> NodeMembers:
        """`GET /v1/walls/{wall}/nodes/{node}/members`: the members of a node, each with every row that joined or left it."""
        wall = signer.place.organization
        return node_members_of(await self._signed_get(NODE_MEMBERS, self.path_of(NODE_MEMBERS, {"wall": wall, "node": node}), signer, read_hash(Asked.MEMBERS, node)))

    async def operation_version(self, signer: Signer, name: str) -> int | None:
        """The version in force of the operation kind `name`, or None when the wall holds none."""
        return await self.kind_version(signer, name, "operation")

    async def deploy(self, project: Id, body: DeployBody) -> DeployAnswer:
        """`POST /v1/walls/{wall}/deploy`: the project's definitions moved toward an environment's wall.

        The front answers a step the engine refused with the deploy's answer, under the status of the step's own code; a refusal of the
        request itself is the body with a `code` at its top. The body tells them apart, never the status.
        """
        sent = await self._send(DEPLOY, self.path_of(DEPLOY, {"wall": project}), {}, json.dumps(body))
        if sent.fields.has("code"):
            raise refusal_of(sent)
        return deploy_answer_of(sent.fields)

    async def checked_contract_version(self) -> int:
        """`GET /v1/contract`, its version held to the SDK's: a product serving another version is a `ContractVersionMismatch`."""
        fields = await self._answered(CONTRACT, self.path_of(CONTRACT, {}), {}, None)
        return contract_version_held(fields.number("version"))

    async def platform_ids(self) -> PlatformIds:
        """`GET /v1/platform`: the ids a portal names in its claims on the platform wall."""
        fields = await self._answered(PLATFORM, self.path_of(PLATFORM, {}), {}, None)
        return PlatformIds(
            parse_id(fields.text("wall")), parse_id(fields.text("origin")), parse_id(fields.text("agent")), parse_id(fields.text("action")), parse_id(fields.text("key"))
        )

    async def portal(self, route: Route, target: str, portal: Signer, action: Id, body: str | None) -> Fields:
        """A platform request: the portal's proof over its method, its path with its query and its body's bytes, in the `jowgik-proof` header.

        `action` is the platform's own action, as `GET /v1/platform` names it.
        """
        text = "" if body is None else body
        proof = portal.proof_of_claim(issue_id(), action, request_hash(route.method, target, text.encode("utf-8")))
        return await self._answered(route, target, {PROOF_HEADER: json.dumps(proof_body(proof))}, body)

    async def translate(self, signer: Signer, project: Id, text: str) -> Translated:
        """`POST /v1/walls/{wall}/acts/named`: a body written with names turned into the body the engine reads, by a proof `signer` signs over the text."""
        wall = signer.place.organization
        body: NamedActRequest = {"project": project, "body": text, "proof": proof_body(signer.proof(written_hash(wall, text)))}
        return translated_of(await self._answered(NAMED_ACT, self.path_of(NAMED_ACT, {"wall": wall}), {}, json.dumps(body)))

    async def named_unit(self, signer: Signer, project: Id, unit: Id, names: list[str]) -> NamedUnit:
        """`POST /v1/walls/{wall}/units/{unit}/named`: a unit read by the fact names asked, by a proof `signer` signs over the unit and the names."""
        wall = signer.place.organization
        body: NamedReadRequest = {"project": project, "names": names, "proof": proof_body(signer.proof(looked_hash(unit, names)))}
        return named_unit_of(await self._answered(NAMED_UNIT, self.path_of(NAMED_UNIT, {"wall": wall, "unit": unit}), {}, json.dumps(body)))

    async def units_of(self, signer: Signer, kind: str) -> KindUnits:
        """`GET /v1/walls/{wall}/units?kind={name}`: the units of a kind, each with the kind and version it is pinned to."""
        wall = signer.place.organization
        target = f"{self.path_of(UNITS_OF, {'wall': wall})}?{KIND_QUERY}={query_value(kind)}"
        return kind_units_of(await self._signed_get(UNITS_OF, target, signer, read_named_hash(Asked.UNITS, wall, kind)))

    async def units_queried(self, signer: Signer, kind: str, text: str) -> Page:
        """`GET /v1/walls/{wall}/units?kind={name}&query={json}`: one page of a kind's units held to the query whose exact JSON text is `text`, signed over that text."""
        wall = signer.place.organization
        target = f"{self.path_of(UNITS_OF, {'wall': wall})}?{KIND_QUERY}={query_value(kind)}&{QUERY}={query_value(text)}"
        return page_of(await self._signed_get(UNITS_OF, target, signer, query_hash(wall, kind, text)))

    async def read_facts(self, signer: Signer, unit: Id) -> UnitFacts:
        """`POST /v1/walls/{wall}/reads`: the facts a unit holds now, by a read `signer` signs over the unit (`ReadBody`)."""
        wall = signer.place.organization
        body: ReadBody = {"unit": unit, "proof": proof_body(signer.proof(read_hash(Asked.FACTS, unit)))}
        return unit_facts_of(await self._answered(READS, self.path_of(READS, {"wall": wall}), {}, json.dumps(body)))

    async def outcome(self, signer: Signer, transaction: Id) -> TransactionOutcome:
        """`GET /v1/walls/{wall}/outcomes/{transaction}`: the transaction's outcome as the record holds it, by a read `signer` signs."""
        wall = signer.place.organization
        return transaction_outcome_of(await self._signed_get(OUTCOME, self.path_of(OUTCOME, {"wall": wall, "transaction": transaction}), signer, read_hash(Asked.OUTCOME, transaction)))

    async def replay(self, signer: Signer) -> Replay:
        """`GET /v1/walls/{wall}/replay`: every stored act of the wall run again, each difference named, by a read `signer` signs."""
        wall = signer.place.organization
        return replay_of(await self._signed_get(REPLAY, self.path_of(REPLAY, {"wall": wall}), signer, read_hash(Asked.REPLAY, wall)))

    async def head(self, signer: Signer, number: int) -> SignedHead:
        """`GET /v1/walls/{wall}/heads/{number}`: the sealer's signed head at the commit's number (from 1), by a read `signer` signs over that number."""
        wall = signer.place.organization
        return signed_head_of(await self._signed_get(HEADS, self.path_of(HEADS, {"wall": wall, "number": str(number)}), signer, read_numbered_hash(Asked.HEADS, wall, number)))

    async def unit_versions(self, signer: Signer, unit: Id) -> UnitVersions:
        """`GET /v1/walls/{wall}/units/{unit}/versions`: every version of a unit, with its transaction, time and facts."""
        wall = signer.place.organization
        return unit_versions_of(await self._signed_get(UNIT_VERSIONS, self.path_of(UNIT_VERSIONS, {"wall": wall, "unit": unit}), signer, read_hash(Asked.VERSIONS, unit)))

    async def _operation(self, operation: WallOperation, target: str, signer: Signer, body: str | None) -> Fields:
        """A wall operation (contract 16): `signer`'s proof over `operation_hash` of the route, the wall, the target and the body's exact
        bytes (empty for a GET), in the `jowgik-proof` header, the body sent as the same text it was hashed from."""
        text = "" if body is None else body
        digest = operation_hash(operation, signer.place.organization, target, text.encode("utf-8"))
        return await self._answered(operation.route, target, {PROOF_HEADER: json.dumps(proof_body(signer.proof(digest)))}, body)

    async def acts_of(self, signer: Signer, acts_filter: ActsFilter) -> ActsList:
        """`GET /v1/walls/{wall}/acts`: the wall's acts in sealed order, each accepted or refused with its code and words, narrowed by
        `acts_filter` (`NO_FILTER` for every act)."""
        target = target_of(self.path_of(OP_ACTS_OF.route, {"wall": signer.place.organization}), acts_query(acts_filter))
        return acts_list_of(await self._operation(OP_ACTS_OF, target, signer, None))

    async def webhooks(self, signer: Signer) -> Webhooks:
        """`GET /v1/walls/{wall}/webhooks`: the wall's webhook endpoints with their recorded deliveries."""
        return webhooks_of(await self._operation(OP_WEBHOOKS, self.path_of(OP_WEBHOOKS.route, {"wall": signer.place.organization}), signer, None))

    async def add_webhook(self, signer: Signer, url: str) -> Webhook:
        """`POST /v1/walls/{wall}/webhooks`: an endpoint added to the wall at `url`, its signing key id made by the front."""
        target = self.path_of(OP_ADD_WEBHOOK.route, {"wall": signer.place.organization})
        body: WebhookBody = {"url": url}
        return webhook_of(await self._operation(OP_ADD_WEBHOOK, target, signer, body_text(body)))

    async def readiness_runs(self, signer: Signer) -> ReadinessRuns:
        """`GET /v1/walls/{wall}/readiness-runs`: the wall's readiness runs, in the order recorded."""
        return readiness_runs_of(await self._operation(OP_READINESS_RUNS, self.path_of(OP_READINESS_RUNS.route, {"wall": signer.place.organization}), signer, None))

    async def add_readiness_run(self, signer: Signer, version: int, suite_exit: int | None = None) -> ReadinessRun:
        """`POST /v1/walls/{wall}/readiness-runs`: one run measuring kind version `version` (from 1) on a sandbox wall. `suite_exit` is
        the exit status of the product's own suite run against the sandbox, sent as `suiteExit` (contract 19, check 6: 0 passes); left
        out, check 6 fails as not measured. The body's keys are in the TypeScript SDK's order, so both SDKs sign the same bytes."""
        target = self.path_of(OP_ADD_READINESS_RUN.route, {"wall": signer.place.organization})
        body: ReadinessBody = {"version": version} if suite_exit is None else {"version": version, "suiteExit": suite_exit}
        return readiness_run_of(await self._operation(OP_ADD_READINESS_RUN, target, signer, body_text(body)))

    async def export_wall(self, signer: Signer) -> ExportMade:
        """`POST /v1/walls/{wall}/exports`: the wall's export to plain Postgres. The front of contract 17 refuses it with JG1595, a `SregRefusal`."""
        body: ExportBody = {}
        return export_made_of(await self._operation(OP_EXPORTS, self.path_of(OP_EXPORTS.route, {"wall": signer.place.organization}), signer, body_text(body)))

    async def verify(self, signer: Signer, kind: VerifySubject, subject: Id) -> Verified:
        """`POST /v1/walls/{wall}/verify`: the record or act `subject` checked against the wall's sealed head."""
        target = self.path_of(OP_VERIFY.route, {"wall": signer.place.organization})
        body: VerifyBody = {"kind": kind, "id": subject}
        return verified_of(await self._operation(OP_VERIFY, target, signer, body_text(body)))

    async def reserve_effect(self, signer: Signer, key: str) -> EffectAnswerBody:
        """`POST /v1/walls/{wall}/effects/reserve`: one effect reserved under its stable operation key."""
        target = self.path_of(OP_RESERVE_EFFECT.route, {"wall": signer.place.organization})
        body: EffectBody = {"key": key}
        return effect_answer_body_of(await self._operation(OP_RESERVE_EFFECT, target, signer, body_text(body)))

    async def confirm_effect(self, signer: Signer, key: str) -> EffectAnswerBody:
        """`POST /v1/walls/{wall}/effects/confirm`: one reserved effect confirmed, issuing its applied permit."""
        target = self.path_of(OP_CONFIRM_EFFECT.route, {"wall": signer.place.organization})
        body: EffectBody = {"key": key}
        return effect_answer_body_of(await self._operation(OP_CONFIRM_EFFECT, target, signer, body_text(body)))

    async def release_effect(self, signer: Signer, key: str) -> EffectAnswerBody:
        """`POST /v1/walls/{wall}/effects/release`: one reserved effect released before confirmation."""
        target = self.path_of(OP_RELEASE_EFFECT.route, {"wall": signer.place.organization})
        body: EffectBody = {"key": key}
        return effect_answer_body_of(await self._operation(OP_RELEASE_EFFECT, target, signer, body_text(body)))

    async def reconcile_effect(self, signer: Signer, key: str) -> EffectAnswerBody:
        """`POST /v1/walls/{wall}/effects/reconcile`: one unknown effect settled as reconciled."""
        target = self.path_of(OP_RECONCILE_EFFECT.route, {"wall": signer.place.organization})
        body: EffectBody = {"key": key}
        return effect_answer_body_of(await self._operation(OP_RECONCILE_EFFECT, target, signer, body_text(body)))

    async def kind_declaring(self, signer: Signer, kind: str) -> KindDeclaring:
        """`GET /v1/walls/{wall}/kinds/{kind}/declaring`: the act that carried the kind's version in force, as the wall sealed it."""
        wall = signer.place.organization
        target = self.path_of(KIND_DECLARING, {"wall": wall, "kind": query_value(kind)})
        return kind_declaring_of(await self._signed_get(KIND_DECLARING, target, signer, read_named_hash(Asked.DECLARING, wall, kind)))


class Front:
    """A client of the front at `base_url`, such as `http://127.0.0.1:8080`: each call of `FrontCalls`, run to its end on the calling thread."""

    def __init__(self, base_url: str, client: httpx.Client | None = None, cold_start_ms: float | None = None) -> None:
        self._calls = FrontCalls(base_url, BlockingTransport(client if client is not None else httpx.Client(timeout=TIMEOUT_SECONDS)), cold_start_ms)

    def path_of(self, route: Route, ids: dict[str, str]) -> str:
        """The path of `route` with `ids` filled in, under the product of the wall they name when a key's place named it."""
        return self._calls.path_of(route, ids)

    close = blocking(FrontCalls.close)
    _send = blocking(FrontCalls._send)
    sign_in = blocking(FrontCalls.sign_in)
    place = blocking(FrontCalls.place)
    act_text = blocking(FrontCalls.act_text)
    act = blocking(FrontCalls.act)
    kinds = blocking(FrontCalls.kinds)
    kind_version = blocking(FrontCalls.kind_version)
    node_members = blocking(FrontCalls.node_members)
    operation_version = blocking(FrontCalls.operation_version)
    deploy = blocking(FrontCalls.deploy)
    checked_contract_version = blocking(FrontCalls.checked_contract_version)
    platform_ids = blocking(FrontCalls.platform_ids)
    portal = blocking(FrontCalls.portal)
    translate = blocking(FrontCalls.translate)
    named_unit = blocking(FrontCalls.named_unit)
    units_of = blocking(FrontCalls.units_of)
    units_queried = blocking(FrontCalls.units_queried)
    read_facts = blocking(FrontCalls.read_facts)
    outcome = blocking(FrontCalls.outcome)
    replay = blocking(FrontCalls.replay)
    head = blocking(FrontCalls.head)
    unit_versions = blocking(FrontCalls.unit_versions)
    acts_of = blocking(FrontCalls.acts_of)
    webhooks = blocking(FrontCalls.webhooks)
    add_webhook = blocking(FrontCalls.add_webhook)
    readiness_runs = blocking(FrontCalls.readiness_runs)
    add_readiness_run = blocking(FrontCalls.add_readiness_run)
    export_wall = blocking(FrontCalls.export_wall)
    verify = blocking(FrontCalls.verify)
    reserve_effect = blocking(FrontCalls.reserve_effect)
    confirm_effect = blocking(FrontCalls.confirm_effect)
    release_effect = blocking(FrontCalls.release_effect)
    reconcile_effect = blocking(FrontCalls.reconcile_effect)
    kind_declaring = blocking(FrontCalls.kind_declaring)
