"""The developer's API (ADR 0005 section 5): a developer's backend writes and reads by kind and fact name, and moves its definitions to an environment, with one client.

    db = sysregister.sreg(url="https://front.example", secret_key=os.environ["SREG_SECRET_KEY"])
    db.deploy(definitions_text, "sandbox", "the first release")
    note = db.kind("Note").start({"status": "draft", "price": amount(500)})
    db.kind("Note").change(note.unit, {"status": "published"})
    notes = db.kind("Note").list(facts=["status", "price"])
    one = db.kind("Note").get(note.unit, ["status", "price"])

Every call is one act or one read signed by the developer's secret key on the environment's wall, as claim.rs signs: the front holds no
secret and signs nothing. Where the key signs is asked of the front once (`GET /v1/keys/{key}/place`), before the first signed call. A
refusal is a `SregRefusal` with the engine's code and, when the reply shows them, its words, its cause and the line of the definitions
it is on.
"""

from __future__ import annotations

import math
from collections.abc import Callable, Mapping, Sequence
from dataclasses import dataclass
from datetime import datetime
from typing import Literal, overload

import httpx

from ._limits import SEALER_INTERVAL_SECONDS, SEALER_TIMEOUT_SECONDS
from ._transport import driven, worded
from .answers import (
    ActCounts,
    AgentKeyList,
    DeployList,
    ExportDump,
    GrantList,
    Holding,
    KindUnit,
    KindVersions,
    LinkedUnit,
    Telemetry,
    UnitAt,
    UnitCounts,
    UnitDated,
    UnitNodes,
    Usage,
    Webhook,
    act_counts_of,
    agent_key_list_of,
    deploy_list_of,
    export_dump_of,
    grant_list_of,
    kind_versions_of,
    telemetry_of,
    unit_at_of,
    unit_counts_of,
    unit_dated_of,
    unit_nodes_of,
    usage_of,
    webhook_of,
)
from .bodies import DeployActBody, DeployBody, EnableWebhookBody, Target
from .claim import Signer
from .client import Applied, Front, FrontCalls, Home, PlaceAnswer
from .acts import Acts, AsyncActs
from .body import Erasure, Written, empty_body, erasures_of, print_body
from .command import Content, Operation, sign_command
from .moves import Move, entry_content
from .operation import OperationArguments, OperationNotDefined, OperationNotHeld, call_content, call_of
from .definitions import Defined, compile_definitions, kind_of
from .grants import AgentCalls, Agents, GrantCalls, Grants
from .graph import GraphAnswer, GraphQuery, graph_answer_of
from .deploy import AppliedAct, KindEnd, MoveRefused, NoDeployRefusal, StepWallForeign, end_command, step_command
from .kind_end import asked_ends, ends_to_move
from .base import SregError
from .history import KindDeclaring, Replay, SignedHead, TransactionOutcome, UnitVersions
from .ids import Id
from .key import OriginKey, Place
from .membership import MembershipCalls, NodeKind, begin_node_body, join_body, leave_body
from .named import FactInput, FactNamesNeeded, NamedFactState, NamedUnit, change_body, start_body
from .node_id import begun_node_id
from .nodes import BegunNode, NodeCalls, NodeClient, NodeKindNotHeld
from .octets import to_base64
from .sign_in import SignedIn, signing_in
from .query import Condition, Order, query_text
from .reads import UnitFacts
from .secretkey import SecretKey
from .fields import Fields
from .ops import body_text, page_query, query_of, target_of
from .token_keys import TokenKeyCalls, TokenKeyClient
from .wire import (
    KIND_QUERY,
    OP_ACT_COUNTS,
    OP_AGENT_KEYS,
    OP_AS_OF,
    OP_DATED,
    OP_DEPLOYS,
    OP_ENABLE_WEBHOOK,
    OP_EXPORT_DUMP,
    OP_GRANTS,
    OP_GRAPH,
    OP_KIND_VERSIONS,
    OP_TELEMETRY,
    OP_UNIT_COUNTS,
    OP_UNIT_NODES,
    USAGE,
    Asked,
    WallOperation,
    deploy_hash,
    proof_body,
    query_value,
    read_hash,
)

DEPLOY_CALLS = 8
"""How many calls of the deploy route one deploy makes: a project's facts, its kinds, the wall's facts, its moves and the kinds it deprecates, each asked by the answer before it, and the ends the developer moves."""


class KeyIsOfAnotherEnvironment(SregError):
    """The deploy's environment is not the one the key is of."""

    def __init__(self, asked: Target, held: Target) -> None:
        super().__init__(f"the secret key is of the {held} environment; a deploy to {asked} needs that environment's key")
        self.asked = asked
        self.held = held


class EnvironmentWallNotFounded(SregError):
    """The key's environment wall is not founded yet, so no unit can be written or read on it."""

    def __init__(self) -> None:
        super().__init__("the key's environment wall is not founded yet: the front answered the key's place without one")


class UnitHasNoVersion(SregError):
    """The front's read of the unit lists no version of it."""

    def __init__(self, unit: Id) -> None:
        super().__init__(f"the read of the unit {unit} lists no version of it")
        self.unit = unit


class UnitOfTransactionNotFound(SregError):
    """The act that started a unit was applied and no unit of the kind carries its transaction."""

    def __init__(self, kind: str, transaction: Id) -> None:
        super().__init__(f"the act {transaction} was applied but no unit of {kind} was started by it")
        self.kind = kind
        self.transaction = transaction


@dataclass(frozen=True)
class StartedUnit:
    """A unit started: the act that started it, and its id."""

    transaction: Id
    time: int
    unit: Id
    first: bool | None = None
    """True when this is the first answer to the act's ask, false for a replay; None from a front of an older contract, which names no marker."""


@dataclass(frozen=True)
class ListedUnit:
    """A unit of a kind in a list, with the facts asked of it by name."""

    unit: Id
    version: int
    """The version of the kind the unit is pinned to."""
    transaction: Id
    facts: tuple[NamedFactState, ...]
    holdings: tuple[Holding, ...] | None = None
    """What the unit holds in each measure; None when no facts were asked, as the unit is read only then."""
    links: tuple[LinkedUnit, ...] | None = None
    """The units it is linked to by the links its kind declares; None when no facts were asked, as the unit is read only then."""


@dataclass(frozen=True)
class ListedPage:
    """One page of a kind's units held to a query, each with the facts asked of it, and the cursor to send as `after` for the next page, none on the last."""

    units: tuple[ListedUnit, ...]
    next: str | None


@dataclass(frozen=True)
class Done:
    """The wall holds the file's version of every kind."""

    applied: tuple[AppliedAct, ...]
    calls: int
    ending: tuple[KindEnd, ...]
    """Each kind of the environment that is deprecated or retired, with its end (`end_date` reads it as a `datetime`)."""


@dataclass(frozen=True)
class DeployTimedOut:
    """The wait for the sealer ran out: these kinds were still unsigned after every call the timeout allows."""

    kinds: tuple[str, ...]
    applied: tuple[AppliedAct, ...]
    calls: int
    ending: tuple[KindEnd, ...]
    """Each kind of the environment that is deprecated or retired, with its end (`end_date` reads it as a `datetime`)."""


@dataclass(frozen=True)
class Refused:
    """The engine refused an act, with its code, its words and every unit that breaks a move named."""

    refusal: MoveRefused
    applied: tuple[AppliedAct, ...]
    calls: int
    ending: tuple[KindEnd, ...]
    """Each kind of the environment that is deprecated or retired, with its end (`end_date` reads it as a `datetime`)."""


@dataclass(frozen=True)
class Unfinished:
    """The calls were used up before the wall held the file."""

    applied: tuple[AppliedAct, ...]
    calls: int
    ending: tuple[KindEnd, ...]
    """Each kind of the environment that is deprecated or retired, with its end (`end_date` reads it as a `datetime`)."""


DeployOutcome = Done | DeployTimedOut | Refused | Unfinished
"""How a deploy ended: every alternative is a case."""


@dataclass(frozen=True)
class DeployProgress:
    """What a deploy tells while it waits: the kinds the sealer has not signed yet."""

    kinds: tuple[str, ...]


class SregCalls:
    """Every call of a developer's environment, for the blocking client (`Sreg`) and the async one (`aio.AsyncSreg`) alike."""

    def __init__(self, front: FrontCalls, secret: SecretKey, defined: Defined | None) -> None:
        self._front = front
        self._nodes = MembershipCalls(front)
        self._secret = secret
        self._defined = defined
        self._placed: PlaceAnswer | None = None

    async def close(self) -> None:
        """Closes the connections this client holds."""
        await self._front.close()

    def kind(self, name: str) -> KindCalls:
        """The kind named `name`: its units are started, changed, listed and read by the names of its facts."""
        return KindCalls(self, name)

    def node_kind(self, name: str) -> NodeCalls:
        """The membership kind named `name`: its nodes are begun, joined, left and read by the units that are their members."""
        return NodeCalls(self, name)

    async def begin_node(self, reason: str, kind: str, state_fact: str, state: str, first: Id, others: Sequence[Id], idempotency_key: str | None = None) -> BegunNode:
        """The act that begins a node of the membership kind `kind` at the version the wall holds, signed here and applied."""
        signer = await self._wall_signer()
        version = await self._front.kind_version(signer, kind, "membership")
        if version is None:
            raise NodeKindNotHeld(kind)
        body = begin_node_body((await self.place()).project.wall, reason, NodeKind(kind, version), state_fact, state, first, list(others))
        applied = await self._nodes.begin_node(signer, body, idempotency_key)
        return BegunNode(begun_node_id(signer.place.organization, applied.transaction, 0), applied.transaction, applied.time)

    async def join_node(self, reason: str, member: Id, node: Id, idempotency_key: str | None = None) -> Applied:
        """The act that joins `member` to `node`, signed here and applied."""
        return await self._nodes.write_link(await self._wall_signer(), join_body(reason, member, node), Operation.JOIN, idempotency_key)

    async def leave_node(self, reason: str, member: Id, node: Id, idempotency_key: str | None = None) -> Applied:
        """The act that takes `member` out of `node`, signed here and applied."""
        return await self._nodes.write_link(await self._wall_signer(), leave_body(reason, member, node), Operation.LEAVE, idempotency_key)

    async def node_members(self, node: Id) -> tuple[Id, ...]:
        """The members of `node` now."""
        return tuple(await self._nodes.current_members(await self._wall_signer(), node))

    async def node_members_by_kind(self, node: Id, kinds: Sequence[str]) -> dict[str, tuple[Id, ...]]:
        """The current members of `node` that are units of each kind asked."""
        found = await self._nodes.members_by_kind(await self._wall_signer(), node, list(kinds))
        return {kind: tuple(units) for kind, units in found.items()}

    async def outcome(self, transaction: Id) -> TransactionOutcome:
        """The transaction `transaction` as the record holds it: applied or refused, with its code, reason, time, trigger, agent and action."""
        return await self._front.outcome(await self._wall_signer(), transaction)

    async def replay(self) -> Replay:
        """Every stored act of the wall run again, each difference named."""
        return await self._front.replay(await self._wall_signer())

    async def head(self, number: int) -> SignedHead:
        """The sealer's signed head of the wall at commit `number` (from 1)."""
        return await self._front.head(await self._wall_signer(), number)

    async def facts(self, unit: Id) -> UnitFacts:
        """The facts the unit `unit` holds now, by the signed read (`POST /v1/walls/{wall}/reads`): each with its stance and the transaction that stated it; a retraction is a line of its own."""
        return await self._front.read_facts(await self._wall_signer(), unit)

    async def versions(self, unit: Id) -> UnitVersions:
        """Every version of the unit `unit`, with its transaction, time and facts."""
        return await self._front.unit_versions(await self._wall_signer(), unit)

    async def declaring(self, kind: str) -> KindDeclaring:
        """The act of the wall that carried the latest version of the kind `kind` in force, as the wall sealed it."""
        return await self._front.kind_declaring(await self._wall_signer(), kind)

    async def usage(self) -> Usage:
        """The wall's usage meters, each with where its counter comes from and whether it is measured, pending or unknown (`GET /v1/walls/{wall}/usage`)."""
        signer = await self._wall_signer()
        wall = signer.place.organization
        return usage_of(await self._front._signed_get(USAGE, self._front.path_of(USAGE, {"wall": wall}), signer, read_hash(Asked.USAGE, wall)))

    async def unit_counts(self, kind: str | None = None) -> UnitCounts:
        """How many units of each kind the key's read grant reaches, or of `kind` alone (`GET /v1/walls/{wall}/units/count`)."""
        return unit_counts_of(await self._operation(OP_UNIT_COUNTS, {}, query_of((KIND_QUERY, kind))))

    async def act_counts(self, since: str, until: str) -> ActCounts:
        """How many acts were accepted and refused from the UTC second `since` to `until`, both held, the refused by code (`GET /v1/walls/{wall}/acts/count`)."""
        return act_counts_of(await self._operation(OP_ACT_COUNTS, {}, query_of(("from", since), ("to", until))))

    async def deploys(self) -> DeployList:
        """The wall's deploy history: each deploy's act with what it updated, and the kinds retired (`GET /v1/walls/{wall}/deploys`)."""
        return deploy_list_of(await self._operation(OP_DEPLOYS, {}))

    async def telemetry(self) -> Telemetry:
        """The wall's requests as the front counted them, by route, key and client (`GET /v1/walls/{wall}/telemetry`)."""
        return telemetry_of(await self._operation(OP_TELEMETRY, {}))

    async def enable_webhook(self, endpoint: Id) -> Webhook:
        """Enables again the webhook endpoint `endpoint` that failed deliveries disabled (`POST /v1/walls/{wall}/webhooks/{endpoint}/enable`)."""
        body: EnableWebhookBody = {}
        return webhook_of(await self._operation(OP_ENABLE_WEBHOOK, {"endpoint": endpoint}, body=body_text(body)))

    async def export_dump(self, through: int, format: Literal[1, 2]) -> ExportDump:
        """The wall's dump through the act `through` of its sequence (`GET /v1/walls/{wall}/exports/{through}`): `format` 1 is the dump to
        plain Postgres, 2 the dump and the wall's signed history through the same act."""
        return export_dump_of(await self._operation(OP_EXPORT_DUMP, {"through": str(through)}, query_of(("format", str(format)))))

    async def agent_keys(self, agent: Id) -> AgentKeyList:
        """The keys of the agent `agent` and the grants it was given (`GET /v1/walls/{wall}/agents/{agent}/keys`)."""
        return agent_key_list_of(await self._operation(OP_AGENT_KEYS, {"agent": agent}))

    async def held_grants(self, limit: int | None = None, after: str | None = None) -> GrantList:
        """One page of the wall's grants, each with its scope (`GET /v1/walls/{wall}/grants`): at most `limit`, past the `next` a page before gave."""
        return grant_list_of(await self._operation(OP_GRANTS, {}, page_query(limit, after)))

    async def unit_nodes(self, unit: Id, limit: int | None = None, after: str | None = None) -> UnitNodes:
        """One page of the nodes the unit `unit` has joined or left (`GET /v1/walls/{wall}/units/{unit}/nodes`): at most `limit`, past the `next` a page before gave."""
        return unit_nodes_of(await self._operation(OP_UNIT_NODES, {"unit": unit}, page_query(limit, after)))

    async def kind_versions(self, kind: str, limit: int | None = None, after: str | None = None) -> KindVersions:
        """One page of the versions of the kind `kind` and the kinds that name it (`GET /v1/walls/{wall}/kinds/{kind}/versions`): at most `limit`, past the `next` a page before gave."""
        return kind_versions_of(await self._operation(OP_KIND_VERSIONS, {"kind": query_value(kind)}, page_query(limit, after)))

    async def as_of(self, unit: Id, at: str) -> UnitAt:
        """The unit `unit` as it stood at the system time `at`, a UTC second (`GET /v1/walls/{wall}/units/{unit}/as-of`)."""
        return unit_at_of(await self._operation(OP_AS_OF, {"unit": unit}, query_of(("at", at))))

    async def dated(self, unit: Id, date: str) -> UnitDated:
        """The unit `unit` as it stood at the business date `date`, a UTC second, with the proof of its version (`GET /v1/walls/{wall}/units/{unit}/dated`)."""
        return unit_dated_of(await self._operation(OP_DATED, {"unit": unit}, query_of(("date", date))))

    async def graph(self, query: GraphQuery) -> GraphAnswer:
        """The query tree `query` read over the wall at one head, its answer in the tree's own shape (`POST /v1/walls/{wall}/graph`, ADR 0019)."""
        return graph_answer_of(await self._operation(OP_GRAPH, {}, body=body_text(query)))

    async def _operation(self, operation: WallOperation, ids: Mapping[str, str], query: str | None = None, body: str | None = None) -> Fields:
        """The operation `operation` of the environment's wall, its path filled with `ids`, signed and sent by the front's calls."""
        signer = await self._wall_signer()
        path = self._front.path_of(operation.route, {"wall": signer.place.organization, **ids})
        return await self._front._operation(operation, target_of(path, query), signer, body)

    async def place(self) -> PlaceAnswer:
        """Where the key signs, read from the front once, before the first signed call."""
        if self._placed is None:
            self._placed = await self._front.place(self._secret)
        return self._placed

    def _signer(self, home: Home) -> Signer:
        return Signer(self._secret.key, Place(home.wall, self._secret.origin, self._secret.key_id, home.agent))

    async def _wall_signer(self) -> Signer:
        wall = (await self.place()).environment_wall
        if wall is None:
            raise EnvironmentWallNotFounded()
        return self._signer(wall)

    async def sign_in(self, publishable: str, token: str, origin: str | None = None, key: OriginKey | None = None) -> SignedIn:
        """Signs an app user in on the environment's wall through the token key `publishable` with the ID token `token` and the page's `origin`, optionally with a device key made before the token; answers where the device key signs."""
        wall = (await self.place()).environment_wall
        if wall is None:
            raise EnvironmentWallNotFounded()
        return await signing_in(self._front, wall.wall, publishable, token, origin, key)

    def definitions(self) -> Defined | None:
        """The definitions the client types values by, when it holds them."""
        return self._defined

    async def validate_definitions(self, definitions: str) -> Defined:
        """Validates a definitions file through the front's one definitions compiler without signing or applying any act: the deploy
        route with no acts, which parses the file and judges its kinds, rules, operation steps, unit references and limits against the
        wall. Returns what the file declares; a refused file raises the engine's `SregRefusal` with its code, line and field.
        """
        placed = await self.place()
        if placed.environment_wall is None:
            raise EnvironmentWallNotFounded()
        project, wall = placed.project, placed.environment_wall
        project_signer, wall_signer = self._signer(project), self._signer(wall)
        body: DeployBody = {
            "definitions": definitions,
            "environment": placed.environment,
            "wall": wall.wall,
            "project_proof": proof_body(project_signer.proof(deploy_hash(project.wall, placed.environment))),
            "wall_proof": proof_body(wall_signer.proof(deploy_hash(wall.wall, placed.environment))),
            "acts": [],
            "ends_kinds": False,
        }
        await self._front.deploy(project.wall, body)
        return compile_definitions(project.wall, definitions)

    async def call(self, operation: str, given: OperationArguments, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        """Calls the operation kind `operation` of the definitions the client holds, giving each parameter its value (a fact's value, or an
        existing unit's id for a unit parameter).

        Everything the operation kind's steps do, a transfer among them, is one act, applied whole or refused whole with the engine's code.
        The act is a signed command, as an act that moves value must be (JG414).
        """
        defined = None if self._defined is None else next((each for each in self._defined.operations if each.name == operation), None)
        if defined is None:
            raise OperationNotDefined(operation)
        signer = await self._wall_signer()
        version = await self._front.operation_version(signer, operation)
        if version is None:
            raise OperationNotHeld(operation)
        said = f"calls {operation}" if reason is None else reason
        command = sign_command(signer, call_content(said, call_of(defined, version, given)), idempotency_key)
        return await self._front.act(signer.place.organization, command)

    async def erase(self, first: Erasure, *others: Erasure, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        """Erases sensitive facts (ADR 0012, design.md section 10): one act, the operation Erase, naming each unit and the names of its
        facts to erase.

        Once the act is in the record, the keys of the values of those facts stated before it are destroyed and a read of them answers
        erased; history and seals stay. The engine refuses the act whole when a fact named is not marked sensitive (JG814).
        """
        erasures = (first, *others)
        said = f"erases facts of {len(erasures)} unit{'' if len(erasures) == 1 else 's'}" if reason is None else reason
        body = empty_body(said)
        body["erasures"] = erasures_of((await self.place()).project.wall, erasures)
        return await self._front.act_text(await self._wall_signer(), print_body(body), Operation.ERASE, idempotency_key)

    async def started(self, kind: str, transaction: Id) -> ListedUnit | None:
        """The unit the transaction `transaction` started in `kind`."""
        units = await self._front.units_of(await self._wall_signer(), kind)
        for each in units.units:
            if each.transaction == transaction:
                return ListedUnit(each.unit, each.version, each.transaction, ())
        return None

    async def write_body(self, reason: str, kind: str, facts: Mapping[str, FactInput], idempotency_key: str | None = None) -> Applied:
        """The act that starts a unit of `kind`, translated by the front, signed here and applied, under `idempotency_key` when given."""
        return await self.write_written(start_body(reason, kind, facts, self._defined), idempotency_key)

    async def write_change(self, reason: str, unit: Id, facts: Mapping[str, FactInput], expect: int | None = None, idempotency_key: str | None = None) -> Applied:
        """The act that states `facts` of `unit`, translated by the front, signed here and applied; with `expect`, only if the unit is still at that version."""
        return await self.write_written(change_body(reason, unit, facts, self._defined, expect), idempotency_key)

    async def write_written(self, written: Written, idempotency_key: str | None = None) -> Applied:
        """The act whose body is `written`, translated by the front, signed here under its one operation and applied, under `idempotency_key` when given."""
        signer = await self._wall_signer()
        translated = await self._front.translate(signer, (await self.place()).project.wall, written.text)
        return await self._front.act_text(signer, translated.body, written.operation, idempotency_key)

    async def started_in(self, kind: str, transaction: Id) -> tuple[Id, ...]:
        """The units of `kind` that the transaction `transaction` started, in the order they were started."""
        units = await self._front.units_of(await self._wall_signer(), kind)
        return tuple(each.unit for each in units.units if each.transaction == transaction)

    async def send_moves(self, reason: str, moves: Sequence[Move], idempotency_key: str | None = None) -> Applied:
        """The act that moves `moves`, one signed command: every move applied, or the engine's refusal of the whole."""
        signer = await self._wall_signer()
        command = sign_command(signer, entry_content(reason, (await self.place()).project.wall, moves), idempotency_key)
        return await self._front.act(signer.place.organization, command)

    def acts(self) -> AsyncActs:
        """The builders of acts of several parts: starts, changes, retracts, joins, leaves or moves, each one act."""
        return AsyncActs(self)

    def grants(self) -> GrantCalls:
        """Grants on the environment's wall: create a grant and revoke one (ADR 0009)."""
        return GrantCalls(self._wall_signer, self._send_command)

    def agents(self) -> AgentCalls:
        """Agents on the environment's wall: start a second agent and rotate an agent's key (ADR 0009)."""
        return AgentCalls(self._wall_signer, self._send_command)

    def token_keys(self) -> TokenKeyCalls:
        """Token keys of the environment's wall: make one, list them and change one's settings (contract 22)."""
        return TokenKeyCalls(self._front, self._wall_signer)

    async def _send_command(self, signer: Signer, content: Content, idempotency_key: str | None = None) -> Applied:
        return await self._front.act(signer.place.organization, sign_command(signer, content, idempotency_key))

    async def list(self, kind: str, names: Sequence[str]) -> tuple[ListedUnit, ...]:
        """The units of `kind`, each with the facts of `names` asked of it."""
        signer = await self._wall_signer()
        project = (await self.place()).project.wall
        units = await self._front.units_of(signer, kind)
        return tuple([await self._listed(signer, project, each, names) for each in units.units])

    async def _listed(self, signer: Signer, project: Id, each: KindUnit, names: Sequence[str]) -> ListedUnit:
        """The unit `each` of a list: with the facts of `names`, its holdings and its links when any are asked, and unread when none are."""
        if not names:
            return ListedUnit(each.unit, each.version, each.transaction, ())
        read = await self._front.named_unit(signer, project, each.unit, [*names])
        return ListedUnit(each.unit, each.version, each.transaction, read.facts, read.holdings, read.links)

    async def list_query(
        self,
        kind: str,
        names: Sequence[str],
        where: Mapping[str, Condition] | None,
        order: Mapping[str, Order] | None,
        limit: int | None,
        after: str | None,
    ) -> ListedPage:
        """One page of the units of `kind` held to the query, each with the facts of `names` asked of it."""
        signer = await self._wall_signer()
        project = (await self.place()).project.wall
        text = query_text(project, kind, self._defined, where, order, limit, after)
        page = await self._front.units_queried(signer, kind, text)
        return ListedPage(tuple([await self._listed(signer, project, each, names) for each in page.units]), page.next)

    async def get(self, unit: Id, names: Sequence[str]) -> NamedUnit:
        """The unit `unit` read by the fact names `names`."""
        return await self._front.named_unit(await self._wall_signer(), (await self.place()).project.wall, unit, list(names))

    async def deploy(
        self,
        definitions: str,
        target: Target,
        reason: str,
        interval: float = SEALER_INTERVAL_SECONDS,
        timeout: float = SEALER_TIMEOUT_SECONDS,
        on_progress: Callable[[DeployProgress], None] | None = None,
        ends: Mapping[str, datetime | int] | None = None,
        ends_kinds: bool = False,
    ) -> DeployOutcome:
        """Moves the definitions to the environment the key is of: the reconciliation loop.

        Each call posts the file and the acts signed so far; the answer's next steps are signed here and posted again, until the wall holds
        the file's version of every kind (`Done`), the engine refuses an act (`Refused`, with its code, its words and every unit that breaks
        a move named), the wait for the sealer runs out (`DeployTimedOut`), or the calls are used up (`Unfinished`). While kinds wait for the
        sealer, the same file and acts are posted again every `interval` seconds, at most ceil(timeout / interval) times.

        A kind the file no longer holds is deprecated last, for three months, and one it holds again is put back. `ends` names when a
        deprecated kind retires instead, by the kind's name: `ends={"Memo": datetime(2027, 6, 30, tzinfo=timezone.utc)}`, or microseconds
        since 1970. A later or an earlier end lengthens or shortens the window, by an act signed once the environment holds the file; an end
        the environment holds already is signed for no second time. The outcome's `ending` names each deprecated or retired kind with its end.

        `reason` is why the definitions change: every act of the deploy is signed with it, and the deploys list, the acts list and a kind's
        versions show it beside the update's tag. A blank reason is refused `ReasonBlank`.
        """
        asked = () if ends is None else asked_ends(ends)
        wait_calls = math.ceil(round(timeout / interval, 9))
        placed = await self.place()
        if target != placed.environment:
            raise KeyIsOfAnotherEnvironment(target, placed.environment)
        if placed.environment_wall is None:
            raise EnvironmentWallNotFounded()
        project, wall = placed.project, placed.environment_wall
        project_signer, wall_signer = self._signer(project), self._signer(wall)
        applied: list[AppliedAct] = []
        acts: list[DeployActBody] = []
        ending: tuple[KindEnd, ...] = ()
        defined: Defined | None = None
        call = 0
        moving = 0
        waiting = 0
        told = False
        while moving < DEPLOY_CALLS:
            call += 1
            body: DeployBody = {
                "definitions": definitions,
                "environment": target,
                "wall": wall.wall,
                "project_proof": proof_body(project_signer.proof(deploy_hash(project.wall, target))),
                "wall_proof": proof_body(wall_signer.proof(deploy_hash(wall.wall, target))),
                "acts": acts,
                "ends_kinds": ends_kinds,
                "reason": reason,
            }
            answer = await self._front.deploy(project.wall, body)
            applied.extend(answer.applied)
            ending = () if answer.kind_ends is None else answer.kind_ends.ending
            if defined is None:
                defined = compile_definitions(project.wall, definitions)
                self._defined = defined
            match answer.refusal:
                case MoveRefused() as refusal:
                    return Refused(refusal, tuple(applied), call, ending)
                case NoDeployRefusal():
                    pass
            if answer.done:
                moves = ends_to_move(asked, ending)
                if not moves:
                    return Done(tuple(applied), call, ending)
                moving += 1
                acts = [{"wall": wall.wall, "command": to_base64(end_command(end, wall_signer, reason).data)} for end in moves]
                continue
            if not answer.next:
                if not answer.sealing:
                    moving += 1
                    continue
                waiting += 1
                if not told:
                    told = True
                    if on_progress is not None:
                        on_progress(DeployProgress(tuple(answer.sealing)))
                if waiting >= wait_calls:
                    return DeployTimedOut(tuple(answer.sealing), tuple(applied), call, ending)
                await self._front.wait(interval)
                continue
            moving += 1
            acts = []
            for step in answer.next:
                if step.wall == project.wall:
                    signer = project_signer
                elif step.wall == wall.wall:
                    signer = wall_signer
                else:
                    raise StepWallForeign(step.wall)
                acts.append({"wall": step.wall, "command": to_base64(step_command(step, signer, defined).data)})
        return Unfinished(tuple(applied), call, ending)


class KindCalls:
    """Every call of one kind's units, by the names of its facts, for the blocking client and the async one alike."""

    def __init__(self, db: SregCalls, name: str) -> None:
        self._db = db
        self.name = name

    async def start(self, facts: Mapping[str, FactInput], reason: str | None = None, idempotency_key: str | None = None) -> StartedUnit:
        """Starts a unit of the kind stating `facts` by name; its id is the one the act's answer names as started, with no unit list read."""
        applied = await self._db.write_body(f"starts a {self.name}" if reason is None else reason, self.name, facts, idempotency_key)
        if len(applied.started) != 1:
            raise UnitOfTransactionNotFound(self.name, applied.transaction)
        return StartedUnit(applied.transaction, applied.time, applied.started[0], applied.first)

    async def change(self, unit: Id, facts: Mapping[str, FactInput], reason: str | None = None, expect: int | None = None, idempotency_key: str | None = None) -> Applied:
        """States `facts` of the unit by name. With `expect`, the version of the unit the caller read (`version_of`): the engine refuses the act
        JG1390, writing nothing, when the unit has moved past it."""
        return await self._db.write_change(f"changes a {self.name}" if reason is None else reason, unit, facts, expect, idempotency_key)

    async def version_of(self, unit: Id) -> int:
        """The latest version of the unit now, to name as `expect` in a change."""
        read = await self._db.get(unit, [])
        if not read.versions:
            raise UnitHasNoVersion(unit)
        return max(each.version for each in read.versions)

    @overload
    async def list(self, facts: Sequence[str] | None = None) -> tuple[ListedUnit, ...]: ...

    @overload
    async def list(
        self,
        facts: Sequence[str] | None = None,
        *,
        where: Mapping[str, Condition] | None = None,
        order: Mapping[str, Order] | None = None,
        limit: int | None = None,
        after: str | None = None,
    ) -> ListedPage: ...

    async def list(
        self,
        facts: Sequence[str] | None = None,
        *,
        where: Mapping[str, Condition] | None = None,
        order: Mapping[str, Order] | None = None,
        limit: int | None = None,
        after: str | None = None,
    ) -> tuple[ListedUnit, ...] | ListedPage:
        """The kind's units, each with the facts of `facts` asked of it (none asked: the units only). With `where`, `order`, `limit` or `after`, one page held to that query, with the cursor of the next."""
        return await self.listed(facts, where, order, limit, after)

    async def listed(
        self,
        facts: Sequence[str] | None,
        where: Mapping[str, Condition] | None,
        order: Mapping[str, Order] | None,
        limit: int | None,
        after: str | None,
    ) -> tuple[ListedUnit, ...] | ListedPage:
        """What `list` answers: every unit when no part of a query is given, one page when any is."""
        names = () if facts is None else facts
        if where is None and order is None and limit is None and after is None:
            return await self._db.list(self.name, names)
        return await self._db.list_query(self.name, names, where, order, limit, after)

    async def get(self, unit: Id, names: Sequence[str] | None = None) -> NamedUnit:
        """One unit with the facts of `names` and every version. With no names, the facts the definitions the client holds list for the kind."""
        if names is not None:
            return await self._db.get(unit, names)
        defined = self._db.definitions()
        kind = None if defined is None else kind_of(defined, self.name)
        if kind is None:
            raise FactNamesNeeded(self.name)
        return await self._db.get(unit, [each.name for each in kind.facts])


@worded(SregCalls)
class Sreg:
    """The client of a developer's environment: each call of `SregCalls`, run to its end on the calling thread."""

    def __init__(self, front: Front, secret: SecretKey, defined: Defined | None) -> None:
        self._calls = SregCalls(front._calls, secret, defined)

    def kind(self, name: str) -> KindClient:
        return KindClient(self, name)

    def node_kind(self, name: str) -> NodeClient:
        return NodeClient(self, name)

    def begin_node(self, reason: str, kind: str, state_fact: str, state: str, first: Id, others: Sequence[Id], idempotency_key: str | None = None) -> BegunNode:
        return driven(self._calls.begin_node(reason, kind, state_fact, state, first, others, idempotency_key))

    def join_node(self, reason: str, member: Id, node: Id, idempotency_key: str | None = None) -> Applied:
        return driven(self._calls.join_node(reason, member, node, idempotency_key))

    def leave_node(self, reason: str, member: Id, node: Id, idempotency_key: str | None = None) -> Applied:
        return driven(self._calls.leave_node(reason, member, node, idempotency_key))

    def node_members(self, node: Id) -> tuple[Id, ...]:
        return driven(self._calls.node_members(node))

    def node_members_by_kind(self, node: Id, kinds: Sequence[str]) -> dict[str, tuple[Id, ...]]:
        return driven(self._calls.node_members_by_kind(node, kinds))

    def outcome(self, transaction: Id) -> TransactionOutcome:
        return driven(self._calls.outcome(transaction))

    def replay(self) -> Replay:
        return driven(self._calls.replay())

    def head(self, number: int) -> SignedHead:
        return driven(self._calls.head(number))

    def facts(self, unit: Id) -> UnitFacts:
        return driven(self._calls.facts(unit))

    def versions(self, unit: Id) -> UnitVersions:
        return driven(self._calls.versions(unit))

    def declaring(self, kind: str) -> KindDeclaring:
        return driven(self._calls.declaring(kind))

    def usage(self) -> Usage:
        return driven(self._calls.usage())

    def unit_counts(self, kind: str | None = None) -> UnitCounts:
        return driven(self._calls.unit_counts(kind))

    def act_counts(self, since: str, until: str) -> ActCounts:
        return driven(self._calls.act_counts(since, until))

    def deploys(self) -> DeployList:
        return driven(self._calls.deploys())

    def telemetry(self) -> Telemetry:
        return driven(self._calls.telemetry())

    def enable_webhook(self, endpoint: Id) -> Webhook:
        return driven(self._calls.enable_webhook(endpoint))

    def export_dump(self, through: int, format: Literal[1, 2]) -> ExportDump:
        return driven(self._calls.export_dump(through, format))

    def agent_keys(self, agent: Id) -> AgentKeyList:
        return driven(self._calls.agent_keys(agent))

    def held_grants(self, limit: int | None = None, after: str | None = None) -> GrantList:
        return driven(self._calls.held_grants(limit, after))

    def unit_nodes(self, unit: Id, limit: int | None = None, after: str | None = None) -> UnitNodes:
        return driven(self._calls.unit_nodes(unit, limit, after))

    def kind_versions(self, kind: str, limit: int | None = None, after: str | None = None) -> KindVersions:
        return driven(self._calls.kind_versions(kind, limit, after))

    def as_of(self, unit: Id, at: str) -> UnitAt:
        return driven(self._calls.as_of(unit, at))

    def dated(self, unit: Id, date: str) -> UnitDated:
        return driven(self._calls.dated(unit, date))

    def graph(self, query: GraphQuery) -> GraphAnswer:
        return driven(self._calls.graph(query))

    def place(self) -> PlaceAnswer:
        return driven(self._calls.place())

    def sign_in(self, publishable: str, token: str, origin: str | None = None, key: OriginKey | None = None) -> SignedIn:
        return driven(self._calls.sign_in(publishable, token, origin, key))

    def definitions(self) -> Defined | None:
        return self._calls.definitions()

    def validate_definitions(self, definitions: str) -> Defined:
        return driven(self._calls.validate_definitions(definitions))

    def call(self, operation: str, given: OperationArguments, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        return driven(self._calls.call(operation, given, reason, idempotency_key))

    def erase(self, first: Erasure, *others: Erasure, reason: str | None = None, idempotency_key: str | None = None) -> Applied:
        return driven(self._calls.erase(first, *others, reason=reason, idempotency_key=idempotency_key))

    def started(self, kind: str, transaction: Id) -> ListedUnit | None:
        return driven(self._calls.started(kind, transaction))

    def write_body(self, reason: str, kind: str, facts: Mapping[str, FactInput], idempotency_key: str | None = None) -> Applied:
        return driven(self._calls.write_body(reason, kind, facts, idempotency_key))

    def write_change(self, reason: str, unit: Id, facts: Mapping[str, FactInput], expect: int | None = None, idempotency_key: str | None = None) -> Applied:
        return driven(self._calls.write_change(reason, unit, facts, expect, idempotency_key))

    def write_written(self, written: Written, idempotency_key: str | None = None) -> Applied:
        return driven(self._calls.write_written(written, idempotency_key))

    def started_in(self, kind: str, transaction: Id) -> tuple[Id, ...]:
        return driven(self._calls.started_in(kind, transaction))

    def send_moves(self, reason: str, moves: Sequence[Move], idempotency_key: str | None = None) -> Applied:
        return driven(self._calls.send_moves(reason, moves, idempotency_key))

    def acts(self) -> Acts:
        return Acts(self)

    def grants(self) -> Grants:
        return Grants(self._wall_signer, self._send_command)

    def agents(self) -> Agents:
        return Agents(self._wall_signer, self._send_command)

    def token_keys(self) -> TokenKeyClient:
        return TokenKeyClient(self._calls.token_keys())

    def _wall_signer(self) -> Signer:
        return driven(self._calls._wall_signer())

    def _send_command(self, signer: Signer, content: Content, idempotency_key: str | None = None) -> Applied:
        return driven(self._calls._send_command(signer, content, idempotency_key))

    def list(self, kind: str, names: Sequence[str]) -> tuple[ListedUnit, ...]:
        return driven(self._calls.list(kind, names))

    def list_query(
        self,
        kind: str,
        names: Sequence[str],
        where: Mapping[str, Condition] | None,
        order: Mapping[str, Order] | None,
        limit: int | None,
        after: str | None,
    ) -> ListedPage:
        return driven(self._calls.list_query(kind, names, where, order, limit, after))

    def get(self, unit: Id, names: Sequence[str]) -> NamedUnit:
        return driven(self._calls.get(unit, names))

    def deploy(
        self,
        definitions: str,
        target: Target,
        reason: str,
        interval: float = SEALER_INTERVAL_SECONDS,
        timeout: float = SEALER_TIMEOUT_SECONDS,
        on_progress: Callable[[DeployProgress], None] | None = None,
        ends: Mapping[str, datetime | int] | None = None,
        ends_kinds: bool = False,
    ) -> DeployOutcome:
        return driven(self._calls.deploy(definitions, target, reason, interval, timeout, on_progress, ends, ends_kinds))


@worded(KindCalls)
class KindClient:
    """One kind's units, by the names of its facts: each call of `KindCalls`, run to its end on the calling thread."""

    def __init__(self, db: Sreg, name: str) -> None:
        self._calls = KindCalls(db._calls, name)
        self.name = name

    def start(self, facts: Mapping[str, FactInput], reason: str | None = None, idempotency_key: str | None = None) -> StartedUnit:
        return driven(self._calls.start(facts, reason, idempotency_key))

    def change(self, unit: Id, facts: Mapping[str, FactInput], reason: str | None = None, expect: int | None = None, idempotency_key: str | None = None) -> Applied:
        return driven(self._calls.change(unit, facts, reason, expect, idempotency_key))

    def version_of(self, unit: Id) -> int:
        return driven(self._calls.version_of(unit))

    @overload
    def list(self, facts: Sequence[str] | None = None) -> tuple[ListedUnit, ...]: ...

    @overload
    def list(
        self,
        facts: Sequence[str] | None = None,
        *,
        where: Mapping[str, Condition] | None = None,
        order: Mapping[str, Order] | None = None,
        limit: int | None = None,
        after: str | None = None,
    ) -> ListedPage: ...

    def list(
        self,
        facts: Sequence[str] | None = None,
        *,
        where: Mapping[str, Condition] | None = None,
        order: Mapping[str, Order] | None = None,
        limit: int | None = None,
        after: str | None = None,
    ) -> tuple[ListedUnit, ...] | ListedPage:
        return driven(self._calls.listed(facts, where, order, limit, after))

    def get(self, unit: Id, names: Sequence[str] | None = None) -> NamedUnit:
        return driven(self._calls.get(unit, names))


def opened(secret_key: str | SecretKey, definitions: str | None) -> tuple[SecretKey, Defined | None]:
    """The secret key read and the definitions compiled, as either client is made with them."""
    secret = SecretKey.parse(secret_key) if isinstance(secret_key, str) else secret_key
    return secret, None if definitions is None else compile_definitions(secret.wall, definitions)


def sreg(url: str, secret_key: str | SecretKey, definitions: str | None = None, client: httpx.Client | None = None, cold_start_ms: float | None = None) -> Sreg:
    """The client of the front at `url`, signing with `secret_key` (its text or the key read).

    With `definitions` (the definitions file's text) a plain number is an amount, a time or a number as the file declares the fact, and a
    read with no names asks the kind's facts. `client` is an `httpx.Client` to send the requests with, when the caller holds one;
    `cold_start_ms` caps the wait for a paused product to wake, 1000 by default.
    """
    secret, defined = opened(secret_key, definitions)
    return Sreg(Front(url, client, cold_start_ms), secret, defined)
