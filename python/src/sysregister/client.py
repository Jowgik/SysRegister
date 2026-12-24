"""The typed client: one function per front route the developer API uses (ADR 0005 section 5; crates/front/src/route.rs).

A signed route takes the `Signer` that signs it as claim.rs signs: no bearer token, no second proof path. Every answer is read by its
fields, a refusal is a `SregRefusal` and an answer that is not the contract's is a `WireError`.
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
from ._http import CONFLICT, CONTENT_TYPE, FORBIDDEN, JSON_MEDIA, OK, ORIGIN, RETRY_AFTER, UNAVAILABLE, USER_AGENT_HEADER
from ._limits import COLD_START_DEFAULT_MS, MILLIS_PER_SECOND, WAKE_FIRST_WAIT_MS, WAKE_HINT_MOST_SECONDS, WAKE_HINT_SECONDS
from ._words import target_of
from .body import body_hash
from .claim import Claim, CustomKey, NoCustomKey, Signer, sign_claim
from .command import Operation, SignedCommand, action_of
from .deploy import DeployAnswer, deploy_answer_of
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
    RefusalWords,
    Repeated,
    Unproven,
    WireError,
    checked_code,
)
from .fields import Fields, parse_json
from .history import (
    KindDeclaring,
    Replay,
    SignedHead,
    TransactionOutcome,
    UnitVersions,
    kind_declaring_of,
    outcome_of,
    replay_of,
    signed_head_of,
    unit_versions_of,
)
from .ids import Id, issue_id, parse_id
from .key import Place
from .named import KindUnits, NamedUnit, Translated, kind_units_of, named_unit_of, translated_of
from .octets import to_base64
from .ops import (
    ActsFilter,
    ActsList,
    ExportMade,
    ReadinessRun,
    ReadinessRuns,
    Verified,
    VerifySubject,
    Webhook,
    Webhooks,
    acts_list_of,
    acts_query,
    body_text,
    export_made_of,
    readiness_run_of,
    readiness_runs_of,
    verified_of,
    webhook_of,
    webhooks_of,
)
from .query import QUERY, Page, page_of, query_hash
from .reads import UnitFacts, unit_facts_of
from .secretkey import SecretKey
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
    OP_ACTS_OF,
    OP_ADD_READINESS_RUN,
    OP_ADD_WEBHOOK,
    OP_EXPORTS,
    OP_READINESS_RUNS,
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
    Target,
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
    """An act the engine applied: its transaction and its time in microseconds."""

    transaction: Id
    time: int


@dataclass(frozen=True)
class Home:
    """A wall and the first agent of it, which a key's claims name there."""

    wall: Id
    agent: Id


@dataclass(frozen=True)
class PlaceAnswer:
    """`GET /v1/keys/{key}/place`: where the developer's key signs."""

    key: Id
    name: str
    environment: Target
    origin: Id
    project: Home
    environment_wall: Home | None
    """The environment's wall, absent until the wall is founded."""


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


def _home_of(fields: Fields) -> Home:
    return Home(parse_id(fields.text("wall")), parse_id(fields.text("agent")))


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
    code = checked_code(fields.text("code"), fields.where)
    match outcome:
        case "unproven":
            return SregRefusal(code, status, Unproven())
        case "refused":
            return SregRefusal(code, status, EngineRefused(parse_id(fields.text("transaction")), fields.number("time")))
        case "repeated":
            return SregRefusal(code, status, Repeated(parse_id(fields.text("transaction")), fields.number("time")))
    raise WireError(fields.where, f"outcome {outcome!r} is none the front names")


def _applied(fields: Fields) -> Applied:
    outcome = fields.text("outcome")
    if outcome != "applied":
        raise WireError(fields.where, f"a 200 answer whose outcome is {outcome!r}, not applied")
    return Applied(parse_id(fields.text("transaction")), fields.number("time"))


_COLD_START_VARIABLE = "SREG_COLD_START_MS"
"""The variable that names the whole wait for a paused product to wake, in milliseconds."""

COLD_START_MS = float(os.environ.get(_COLD_START_VARIABLE, COLD_START_DEFAULT_MS))

_WAKING_ANSWER = '{"refused":"unproven"}'
"""What the gate answers, with 403, to a signed ask of a paused product."""


def wake_delay_seconds(status: int, text: str, retry_after: str | None) -> float | None:
    """Seconds to wait before the one retry of a waking product's answer, or None when the answer is not the gate's wake answer."""
    if status == UNAVAILABLE and retry_after is not None:
        try:
            seconds = float(retry_after)
        except ValueError:
            return WAKE_HINT_SECONDS
        return min(seconds, WAKE_HINT_MOST_SECONDS) if seconds > 0 else WAKE_HINT_SECONDS
    if status == FORBIDDEN and text.strip() == _WAKING_ANSWER:
        return WAKE_HINT_SECONDS
    return None


class Front:
    """A client of the front at `base_url`, such as `http://127.0.0.1:8080`."""

    def __init__(self, base_url: str, client: httpx.Client | None = None, cold_start_ms: float | None = None) -> None:
        self._base = base_url[:-1] if base_url.endswith("/") else base_url
        self._client = client if client is not None else httpx.Client(timeout=TIMEOUT_SECONDS)
        self._cold_start_ms = cold_start_ms if cold_start_ms is not None else COLD_START_MS
        self._products: dict[Id, Id] = {}
        """The product of each wall a key's place named (`place`): a wall is of one product for good."""

    def close(self) -> None:
        """Closes the connections this client holds."""
        self._client.close()

    def path_of(self, route: Route, ids: dict[str, str]) -> str:
        """The path of `route` with `ids` filled in, under the product of the wall they name when a key's place named it."""
        for wall, product in self._products.items():
            if ids.get("wall") == wall:
                return path_of(route, {"product": product, **ids})
        return path_of(route, ids)

    def _send(self, route: Route, target: str, headers: dict[str, str], body: str | None) -> _Sent:
        sent_headers = {CONTENT_TYPE: JSON_MEDIA, USER_AGENT_HEADER: USER_AGENT, **product_header(target), **headers}
        started = time.monotonic()
        warmed = False
        step = 0
        while True:
            try:
                reply = self._client.request(route.method, f"{self._base}{target}", headers=sent_headers, content=None if body is None else body.encode("utf-8"))
            except httpx.HTTPError as failure:
                raise SregTransportError(route.method, target, failure) from failure
            text = reply.text
            retry_after = reply.headers.get(RETRY_AFTER)
            hint = wake_delay_seconds(reply.status_code, text, retry_after)
            if hint is None:
                return _Sent(reply.status_code, Fields(f"{route.method} {target}", parse_json(text)))
            if reply.status_code == FORBIDDEN and not warmed:
                warmed = True
                # The gate refuses a place ask on a paused product and wakes nothing; the unsigned contract read wakes the product.
                try:
                    self._client.request(CONTRACT.method, f"{self._base}{CONTRACT.path}", headers={USER_AGENT_HEADER: USER_AGENT})
                except httpx.HTTPError:
                    # The warm read failing leaves the next ask, sent now, to answer for the product: its own failure is raised.
                    pass
                continue
            elapsed = (time.monotonic() - started) * MILLIS_PER_SECOND
            if elapsed >= self._cold_start_ms:
                raise SregTransportError(route.method, target, RuntimeError(f"the product did not wake within {int(elapsed)} ms: the gate answered {reply.status_code}"))
            remaining = self._cold_start_ms - elapsed
            hint_ms = hint * MILLIS_PER_SECOND
            backoff = min(WAKE_FIRST_WAIT_MS * (2 ** step), remaining)
            wait_ms = hint_ms if reply.status_code == UNAVAILABLE and retry_after is not None else max(backoff, hint_ms)
            step += 1
            time.sleep(min(wait_ms, remaining) / MILLIS_PER_SECOND)

    def _answered(self, route: Route, target: str, headers: dict[str, str], body: str | None) -> Fields:
        """A 200 answer's fields, or the refusal a non-200 answer is."""
        sent = self._send(route, target, headers, body)
        if sent.status == OK:
            return sent.fields
        raise refusal_of(sent)

    def _signed_get(self, route: Route, target: str, signer: Signer, digest: bytes) -> Fields:
        """A signed read of a wall by a GET: the proof of `digest` in the header, the answer's fields."""
        return self._answered(route, target, {PROOF_HEADER: json.dumps(proof_body(signer.proof(digest)))}, None)

    def sign_in(self, wall: Id, body: dict[str, str], origin: str | None) -> dict[str, str]:
        """`POST /v1/walls/{wall}/sign-in`: the app user's sign-in, answered with the ids where the device key signs."""
        headers = {} if origin is None else {ORIGIN: origin}
        fields = self._answered(SIGN_IN, self.path_of(SIGN_IN, {"wall": wall}), headers, json.dumps(body))
        return {"wall": fields.text("wall"), "agent": fields.text("agent"), "origin": fields.text("origin"), "key": fields.text("key")}

    def place(self, secret: SecretKey) -> PlaceAnswer:
        """`GET /v1/keys/{key}/place`: where the key signs, proven by the key.

        The claim names the wall the secret holds and the key's origin and id; its agent is the key's id, as the key does not know its
        agent yet (it is what this route answers).
        """
        agent_asked = secret.key_id
        claim = Claim(secret.wall, issue_id(), secret.origin, agent_asked, issue_id(), read_hash(Asked.PLACE, secret.key_id), NoCustomKey())
        header = json.dumps(proof_body(sign_claim(secret.key, secret.key_id, claim)))
        fields = self._answered(PLACE, self.path_of(PLACE, {"key": secret.key_id}), {PROOF_HEADER: header}, None)
        environment_wall = _home_of(fields.object("environment_wall")) if fields.has("environment_wall") else None
        project = _home_of(fields.object("project"))
        # A front of contract 27 names no product: its walls are asked for by their own paths, as that contract has them.
        if fields.has("product"):
            product = parse_id(fields.text("product"))
            self._products[project.wall] = product
            if environment_wall is not None:
                self._products[environment_wall.wall] = product
        return PlaceAnswer(
            key=parse_id(fields.text("key")),
            name=fields.text("name"),
            environment=target_of(fields.text("environment"), fields.where),
            origin=parse_id(fields.text("origin")),
            project=project,
            environment_wall=environment_wall,
        )

    def act_text(self, signer: Signer, text: str, operation: Operation | Sequence[Operation], idempotency_key: str | None = None) -> Applied:
        """`POST /v1/walls/{wall}/acts` for a body whose exact text is given: its hash signed by `signer` under the action of `operation`, the operation or mixed operations the body calls. With `idempotency_key`, the claim carries it as its custom key."""
        digest = body_hash(text)
        place: Place = signer.place
        custom = NoCustomKey() if idempotency_key is None else CustomKey(idempotency_key)
        claim = Claim(place.organization, issue_id(), place.origin, place.agent, action_of(operation), digest, custom)
        sent = {"body": text, "hash": to_base64(digest), "proof": proof_body(sign_claim(signer.key, place.key_id, claim))}
        return _applied(self._answered(ACTS, self.path_of(ACTS, {"wall": place.organization}), {}, json.dumps(sent)))

    def act(self, organization: Id, command: SignedCommand) -> Applied:
        """`POST /v1/walls/{wall}/acts` for a signed command: the form an act that moves value takes, its claim carrying the custom key."""
        return _applied(self._answered(ACTS, self.path_of(ACTS, {"wall": organization}), {}, json.dumps({"command": to_base64(command.data)})))

    def kind_version(self, signer: Signer, name: str, class_name: KindClass) -> int | None:
        """`GET /v1/walls/{wall}/kinds`: the version in force of the kind `name` of the class `class_name`, or None when the wall holds none."""
        wall = signer.place.organization
        for each in self._signed_get(KINDS, self.path_of(KINDS, {"wall": wall}), signer, read_hash(Asked.KINDS, wall)).entries("kinds"):
            if each.text("name") == name and each.text("class_name") == class_name:
                return each.number("version")
        return None

    def operation_version(self, signer: Signer, name: str) -> int | None:
        """The version in force of the operation kind `name`, or None when the wall holds none."""
        return self.kind_version(signer, name, "operation")

    def deploy(self, project: Id, body: dict[str, object]) -> DeployAnswer:
        """`POST /v1/walls/{wall}/deploy`: the project's definitions moved toward an environment's wall.

        The answer of a call that applied an act the engine refused is a 409 that holds the answer, and is read as one.
        """
        sent = self._send(DEPLOY, self.path_of(DEPLOY, {"wall": project}), {}, json.dumps(body))
        if sent.status == OK or (sent.status == CONFLICT and not sent.fields.has("code")):
            return deploy_answer_of(sent.fields)
        raise refusal_of(sent)

    def checked_contract_version(self) -> int:
        """`GET /v1/contract`, its version held to the SDK's: a product serving another version is a `ContractVersionMismatch`."""
        fields = self._answered(CONTRACT, self.path_of(CONTRACT, {}), {}, None)
        return contract_version_held(fields.number("version"))

    def platform_ids(self) -> PlatformIds:
        """`GET /v1/platform`: the ids a portal names in its claims on the platform wall."""
        fields = self._answered(PLATFORM, self.path_of(PLATFORM, {}), {}, None)
        return PlatformIds(
            parse_id(fields.text("wall")), parse_id(fields.text("origin")), parse_id(fields.text("agent")), parse_id(fields.text("action")), parse_id(fields.text("key"))
        )

    def portal(self, route: Route, target: str, portal: Signer, action: Id, body: str | None) -> Fields:
        """A platform request: the portal's proof over its method, its path with its query and its body's bytes, in the `jowgik-proof` header.

        `action` is the platform's own action, as `GET /v1/platform` names it.
        """
        text = "" if body is None else body
        proof = portal.proof_of_claim(issue_id(), action, request_hash(route.method, target, text.encode("utf-8")))
        return self._answered(route, target, {PROOF_HEADER: json.dumps(proof_body(proof))}, body)

    def translate(self, signer: Signer, project: Id, text: str) -> Translated:
        """`POST /v1/walls/{wall}/acts/named`: a body written with names turned into the body the engine reads, by a proof `signer` signs over the text."""
        wall = signer.place.organization
        body = {"project": project, "body": text, "proof": proof_body(signer.proof(written_hash(wall, text)))}
        return translated_of(self._answered(NAMED_ACT, self.path_of(NAMED_ACT, {"wall": wall}), {}, json.dumps(body)))

    def named_unit(self, signer: Signer, project: Id, unit: Id, names: list[str]) -> NamedUnit:
        """`POST /v1/walls/{wall}/units/{unit}/named`: a unit read by the fact names asked, by a proof `signer` signs over the unit and the names."""
        wall = signer.place.organization
        body = {"project": project, "names": names, "proof": proof_body(signer.proof(looked_hash(unit, names)))}
        return named_unit_of(self._answered(NAMED_UNIT, self.path_of(NAMED_UNIT, {"wall": wall, "unit": unit}), {}, json.dumps(body)))

    def units_of(self, signer: Signer, kind: str) -> KindUnits:
        """`GET /v1/walls/{wall}/units?kind={name}`: the units of a kind, each with the kind and version it is pinned to."""
        wall = signer.place.organization
        target = f"{self.path_of(UNITS_OF, {'wall': wall})}?{KIND_QUERY}={query_value(kind)}"
        return kind_units_of(self._signed_get(UNITS_OF, target, signer, read_named_hash(Asked.UNITS, wall, kind)))

    def units_queried(self, signer: Signer, kind: str, text: str) -> Page:
        """`GET /v1/walls/{wall}/units?kind={name}&query={json}`: one page of a kind's units held to the query whose exact JSON text is `text`, signed over that text."""
        wall = signer.place.organization
        target = f"{self.path_of(UNITS_OF, {'wall': wall})}?{KIND_QUERY}={query_value(kind)}&{QUERY}={query_value(text)}"
        return page_of(self._signed_get(UNITS_OF, target, signer, query_hash(wall, kind, text)))

    def read_facts(self, signer: Signer, unit: Id) -> UnitFacts:
        """`POST /v1/walls/{wall}/reads`: the facts a unit holds now, by a read `signer` signs over the unit (`ReadBody`)."""
        wall = signer.place.organization
        body = {"unit": unit, "proof": proof_body(signer.proof(read_hash(Asked.FACTS, unit)))}
        return unit_facts_of(self._answered(READS, self.path_of(READS, {"wall": wall}), {}, json.dumps(body)))

    def outcome(self, signer: Signer, transaction: Id) -> TransactionOutcome:
        """`GET /v1/walls/{wall}/outcomes/{transaction}`: the transaction's outcome as the record holds it, by a read `signer` signs."""
        wall = signer.place.organization
        return outcome_of(self._signed_get(OUTCOME, self.path_of(OUTCOME, {"wall": wall, "transaction": transaction}), signer, read_hash(Asked.OUTCOME, transaction)))

    def replay(self, signer: Signer) -> Replay:
        """`GET /v1/walls/{wall}/replay`: every stored act of the wall run again, each difference named, by a read `signer` signs."""
        wall = signer.place.organization
        return replay_of(self._signed_get(REPLAY, self.path_of(REPLAY, {"wall": wall}), signer, read_hash(Asked.REPLAY, wall)))

    def head(self, signer: Signer, number: int) -> SignedHead:
        """`GET /v1/walls/{wall}/heads/{number}`: the sealer's signed head at the commit's number (from 1), by a read `signer` signs over that number."""
        wall = signer.place.organization
        return signed_head_of(self._signed_get(HEADS, self.path_of(HEADS, {"wall": wall, "number": str(number)}), signer, read_numbered_hash(Asked.HEADS, wall, number)))

    def unit_versions(self, signer: Signer, unit: Id) -> UnitVersions:
        """`GET /v1/walls/{wall}/units/{unit}/versions`: every version of a unit, with its transaction, time and facts."""
        wall = signer.place.organization
        return unit_versions_of(self._signed_get(UNIT_VERSIONS, self.path_of(UNIT_VERSIONS, {"wall": wall, "unit": unit}), signer, read_hash(Asked.VERSIONS, unit)))

    def _operation(self, operation: WallOperation, target: str, signer: Signer, body: str | None) -> Fields:
        """A wall operation (contract 16): `signer`'s proof over `operation_hash` of the route, the wall, the target and the body's exact
        bytes (empty for a GET), in the `jowgik-proof` header, the body sent as the same text it was hashed from."""
        text = "" if body is None else body
        digest = operation_hash(operation, signer.place.organization, target, text.encode("utf-8"))
        return self._answered(operation.route, target, {PROOF_HEADER: json.dumps(proof_body(signer.proof(digest)))}, body)

    def acts_of(self, signer: Signer, acts_filter: ActsFilter) -> ActsList:
        """`GET /v1/walls/{wall}/acts`: the wall's acts in sealed order, each accepted or refused with its code and words, narrowed by
        `acts_filter` (`NO_FILTER` for every act)."""
        path = self.path_of(OP_ACTS_OF.route, {"wall": signer.place.organization})
        query = acts_query(acts_filter)
        target = path if query is None else f"{path}?{query}"
        return acts_list_of(self._operation(OP_ACTS_OF, target, signer, None))

    def webhooks(self, signer: Signer) -> Webhooks:
        """`GET /v1/walls/{wall}/webhooks`: the wall's webhook endpoints with their recorded deliveries."""
        return webhooks_of(self._operation(OP_WEBHOOKS, self.path_of(OP_WEBHOOKS.route, {"wall": signer.place.organization}), signer, None))

    def add_webhook(self, signer: Signer, url: str) -> Webhook:
        """`POST /v1/walls/{wall}/webhooks`: an endpoint added to the wall at `url`, its signing key id made by the front."""
        target = self.path_of(OP_ADD_WEBHOOK.route, {"wall": signer.place.organization})
        return webhook_of(self._operation(OP_ADD_WEBHOOK, target, signer, body_text({"url": url})))

    def readiness_runs(self, signer: Signer) -> ReadinessRuns:
        """`GET /v1/walls/{wall}/readiness-runs`: the wall's readiness runs, in the order recorded."""
        return readiness_runs_of(self._operation(OP_READINESS_RUNS, self.path_of(OP_READINESS_RUNS.route, {"wall": signer.place.organization}), signer, None))

    def add_readiness_run(self, signer: Signer, version: int, suite_exit: int | None = None) -> ReadinessRun:
        """`POST /v1/walls/{wall}/readiness-runs`: one run measuring kind version `version` (from 1) on a sandbox wall. `suite_exit` is
        the exit status of the product's own suite run against the sandbox, sent as `suiteExit` (contract 19, check 6: 0 passes); left
        out, check 6 fails as not measured. The body's keys are in the TypeScript SDK's order, so both SDKs sign the same bytes."""
        target = self.path_of(OP_ADD_READINESS_RUN.route, {"wall": signer.place.organization})
        body: dict[str, object] = {"version": version} if suite_exit is None else {"version": version, "suiteExit": suite_exit}
        return readiness_run_of(self._operation(OP_ADD_READINESS_RUN, target, signer, body_text(body)))

    def export_wall(self, signer: Signer) -> ExportMade:
        """`POST /v1/walls/{wall}/exports`: the wall's export to plain Postgres. The front of contract 17 refuses it with JG1595, a `SregRefusal`."""
        return export_made_of(self._operation(OP_EXPORTS, self.path_of(OP_EXPORTS.route, {"wall": signer.place.organization}), signer, body_text({})))

    def verify(self, signer: Signer, kind: VerifySubject, subject: Id) -> Verified:
        """`POST /v1/walls/{wall}/verify`: the record or act `subject` checked against the wall's sealed head."""
        target = self.path_of(OP_VERIFY.route, {"wall": signer.place.organization})
        return verified_of(self._operation(OP_VERIFY, target, signer, body_text({"kind": kind, "id": subject})))

    def kind_declaring(self, signer: Signer, kind: str) -> KindDeclaring:
        """`GET /v1/walls/{wall}/kinds/{kind}/declaring`: the act that carried the kind's version in force, as the wall sealed it."""
        wall = signer.place.organization
        target = self.path_of(KIND_DECLARING, {"wall": wall, "kind": query_value(kind)})
        return kind_declaring_of(self._signed_get(KIND_DECLARING, target, signer, read_named_hash(Asked.DECLARING, wall, kind)))
