"""Made by sdk/python/scripts/routes.py from docs/contract.json, the front's own answer to `GET /v1/contract`: never edited by hand.

Written again by: python3 sdk/python/scripts/routes.py python-answers > sdk/python/src/sysregister/answers.py
Every answer the contract shows a schema of: its type and its reader. A field that is absent, of another type or malformed is a
`WireError` naming it; a field the contract says is left out or null is None.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import cast, Literal

from ._answer_reads import bytes_of, code_of, cursor_of, fact_of, id_of, ids_of, secret_of, shown_once_of, siblings_of, sized_of, stance_in, word_of
from ._sizes import HASH_BYTES, KEY_BYTES, SIGNATURE_BYTES
from .bodies import Target
from .fact import FactValue, Stance
from .fields import Fields
from .ids import Id
from .secretkey import SecretKey, ShownOnce

__all__ = [
    "Suggestion",
    "suggestion_of",
    "CreationAnswer",
    "creation_answer_of",
    "ActApplied",
    "ActRefused",
    "ActRepeated",
    "ActUnproven",
    "ActAnswer",
    "act_answer_of",
    "BlockEntry",
    "block_entry_of",
    "SealedBlock",
    "sealed_block_of",
    "CallArgument",
    "call_argument_of",
    "CallUnit",
    "call_unit_of",
    "ActCall",
    "act_call_of",
    "LeafProof",
    "leaf_proof_of",
    "ChangedVersion",
    "changed_version_of",
    "OutcomeFact",
    "outcome_fact_of",
    "KindRule",
    "kind_rule_of",
    "GrantClause",
    "grant_clause_of",
    "HeldGrant",
    "held_grant_of",
    "OutcomeMembership",
    "outcome_membership_of",
    "OutcomeMove",
    "outcome_move_of",
    "TransactionOutcome",
    "transaction_outcome_of",
    "AppliedAct",
    "applied_act_of",
    "KindEnd",
    "kind_end_of",
    "KindEnds",
    "kind_ends_of",
    "DeclareFacts",
    "DeclareKind",
    "Move",
    "DeprecateKind",
    "KeepKind",
    "Step",
    "step_of",
    "UnitsUnrecorded",
    "units_unrecorded_of",
    "MoveRefused",
    "move_refused_of",
    "DeployAnswer",
    "deploy_answer_of",
    "NoDeployRefusal",
    "DeployRefusal",
    "Translation",
    "translation_of",
    "StatedFact",
    "UnstatedFact",
    "NamedFactState",
    "named_fact_state_of",
    "Holding",
    "holding_of",
    "LinkedUnit",
    "linked_unit_of",
    "NamedVersionFact",
    "named_version_fact_of",
    "NamedVersion",
    "named_version_of",
    "NamedUnit",
    "named_unit_of",
    "MemberChange",
    "member_change_of",
    "NodeMember",
    "node_member_of",
    "NodeMembers",
    "node_members_of",
    "KindUnit",
    "kind_unit_of",
    "KindUnits",
    "kind_units_of",
    "Page",
    "page_of",
    "KindCount",
    "kind_count_of",
    "UnitCounts",
    "unit_counts_of",
    "VersionFact",
    "version_fact_of",
    "UnitVersion",
    "unit_version_of",
    "UnitVersions",
    "unit_versions_of",
    "FactLimits",
    "fact_limits_of",
    "KindFact",
    "kind_fact_of",
    "CountBody",
    "count_body_of",
    "PairBody",
    "pair_body_of",
    "NodeBody",
    "node_body_of",
    "ExpansionStep",
    "expansion_step_of",
    "KindParameter",
    "kind_parameter_of",
    "OperationBody",
    "operation_body_of",
    "Transition",
    "transition_of",
    "ValueBody",
    "value_body_of",
    "RecordBody",
    "record_body_of",
    "KindEffect",
    "kind_effect_of",
    "TransactionBody",
    "transaction_body_of",
    "HeldKind",
    "held_kind_of",
    "OrganizationKinds",
    "organization_kinds_of",
    "SignedHead",
    "signed_head_of",
    "SealedFact",
    "sealed_fact_of",
    "SealedAction",
    "sealed_action_of",
    "KindDeclaring",
    "kind_declaring_of",
    "Home",
    "home_of",
    "PlaceAnswer",
    "place_answer_of",
    "IssuedKey",
    "issued_key_of",
    "ListedKey",
    "listed_key_of",
    "KeyList",
    "key_list_of",
    "ProductDeleted",
    "product_deleted_of",
    "UsageMeter",
    "usage_meter_of",
    "UsageDay",
    "usage_day_of",
    "UsageTimeMeter",
    "usage_time_meter_of",
    "UsagePeriod",
    "usage_period_of",
    "Usage",
    "usage_of",
    "KindUpdate",
    "kind_update_of",
    "ActRow",
    "act_row_of",
    "ActsList",
    "acts_list_of",
    "CodeCount",
    "code_count_of",
    "ActCounts",
    "act_counts_of",
    "Delivery",
    "delivery_of",
    "Webhook",
    "webhook_of",
    "Webhooks",
    "webhooks_of",
    "ReadinessCheck",
    "readiness_check_of",
    "ReadinessRun",
    "readiness_run_of",
    "ReadinessRuns",
    "readiness_runs_of",
    "ExportTable",
    "export_table_of",
    "ExportMade",
    "export_made_of",
    "ExportTransaction",
    "export_transaction_of",
    "ExportHistory",
    "export_history_of",
    "ExportDump",
    "export_dump_of",
    "Verified",
    "verified_of",
    "DeployedKind",
    "deployed_kind_of",
    "DeployRow",
    "deploy_row_of",
    "RetiredKind",
    "retired_kind_of",
    "DeployList",
    "deploy_list_of",
    "ClientRequests",
    "client_requests_of",
    "KeyRequests",
    "key_requests_of",
    "RefusedProofs",
    "refused_proofs_of",
    "RequestRow",
    "request_row_of",
    "StatusClassRequests",
    "status_class_requests_of",
    "RouteRequests",
    "route_requests_of",
    "WallTelemetry",
    "wall_telemetry_of",
    "Telemetry",
    "telemetry_of",
    "DeveloperInvited",
    "developer_invited_of",
    "ProductRenamed",
    "product_renamed_of",
    "ProductStopped",
    "product_stopped_of",
    "ProductRestored",
    "product_restored_of",
    "ProductRolledBack",
    "product_rolled_back_of",
    "MemberRemoved",
    "member_removed_of",
    "AgentGrant",
    "agent_grant_of",
    "AgentKeyRow",
    "agent_key_row_of",
    "AgentKeyList",
    "agent_key_list_of",
    "UnitNode",
    "unit_node_of",
    "UnitNodes",
    "unit_nodes_of",
    "GrantList",
    "grant_list_of",
    "KindDependence",
    "kind_dependence_of",
    "KindVersion",
    "kind_version_of",
    "KindVersions",
    "kind_versions_of",
    "AgentOperations",
    "agent_operations_of",
    "EnvironmentOperations",
    "environment_operations_of",
    "ProductOperations",
    "product_operations_of",
    "PlatformOperations",
    "platform_operations_of",
    "TokenIssuer",
    "token_issuer_of",
    "TokenKeySettings",
    "token_key_settings_of",
    "TokenKey",
    "token_key_of",
    "TokenKeys",
    "token_keys_of",
    "StatementLine",
    "statement_line_of",
    "Statement",
    "statement_of",
    "UnitAtFact",
    "unit_at_fact_of",
    "NetHolding",
    "net_holding_of",
    "UnitAt",
    "unit_at_of",
    "UnitDated",
    "unit_dated_of",
    "SignInAnswer",
    "sign_in_answer_of",
    "EffectAnswerBody",
    "effect_answer_body_of",
]


@dataclass(frozen=True)
class Suggestion:
    """One of `suggestions` of `CreationAnswer`."""

    unit: Id
    says: str
    """what of the unit or node breaks the version moved to, and the change that brings it to that version; a sensitive value is never in it"""


def suggestion_of(fields: Fields) -> Suggestion:
    return Suggestion(
        unit=id_of(fields, "unit"),
        says=fields.text("says"),
    )


@dataclass(frozen=True)
class CreationAnswer:
    """The answer of `POST /v1/walls/{wall}/founding`."""

    outcome: Literal["applied", "refused", "repeated", "unproven"]
    """applied, refused, repeated or unproven"""
    key: str
    """the name of the wall's first key"""
    transaction: Id | None
    """the act's transaction, or the first refusal's when the act repeats it; left out for an unproven act, which records none"""
    time: int | None
    """microseconds, the time of the act; left out for an unproven act"""
    code: str | None
    """the refusal's code; null for an applied act; null from a front of an older contract, which does not name it"""
    first: bool | None
    """true when this is the first answer to its ask, false for a replay or a repeated outcome (never left out as false); left out for an unproven act, which records no outcome"""
    started: tuple[Id, ...] | None
    """a unit an applied act started, in the order the command named them; null from a front of an older contract, which does not name it"""
    count: int | None
    """how many attempts the repeated refusal has had, the first refusal counted; left out for an applied act, a first refusal and an unproven act"""
    first_time: int | None
    """microseconds, the writer's time of the first refusal of the history; left out for an applied act, a first refusal and an unproven act"""
    last_time: int | None
    """microseconds, the writer's time of the latest attempt of the history; left out for an applied act, a first refusal and an unproven act"""
    actor: Id | None
    """the agent that made the repeated refusal's attempts; left out for an applied act, a first refusal and an unproven act"""
    next: str | None
    """the refusal's next step; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    says: str | None
    """what the refusal says; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    suggestions: tuple[Suggestion, ...] | None
    """null from a front of an older contract, which does not name it"""
    units: tuple[Id, ...] | None
    """a unit an applied act made a version of, or a unit or node that breaks the version a refused move goes to; null from a front of an older contract, which does not name it"""


def creation_answer_of(fields: Fields) -> CreationAnswer:
    return CreationAnswer(
        outcome=word_of(fields, "outcome", ("applied", "refused", "repeated", "unproven")),
        key=fields.text("key"),
        transaction=id_of(fields, "transaction") if fields.has("transaction") else None,
        time=fields.number("time") if fields.has("time") else None,
        code=None if not fields.has("code") or fields.is_null("code") else code_of(fields, "code"),
        first=fields.boolean("first") if fields.has("first") else None,
        started=ids_of(fields, "started") if fields.has("started") else None,
        count=fields.number("count") if fields.has("count") else None,
        first_time=fields.number("firstTime") if fields.has("firstTime") else None,
        last_time=fields.number("lastTime") if fields.has("lastTime") else None,
        actor=id_of(fields, "actor") if fields.has("actor") else None,
        next=None if not fields.has("next") or fields.is_null("next") else fields.text("next"),
        says=None if not fields.has("says") or fields.is_null("says") else fields.text("says"),
        suggestions=tuple(suggestion_of(each) for each in fields.entries("suggestions")) if fields.has("suggestions") else None,
        units=ids_of(fields, "units") if fields.has("units") else None,
    )


@dataclass(frozen=True)
class ActApplied:
    """`ActAnswer` whose `outcome` is "applied"."""

    transaction: Id
    """the act's transaction, or the first refusal's when the act repeats it; left out for an unproven act, which records none"""
    time: int
    """microseconds, the time of the act; left out for an unproven act"""
    units: tuple[Id, ...] | None
    """a unit an applied act made a version of, or a unit or node that breaks the version a refused move goes to; null from a front of an older contract, which does not name it"""
    started: tuple[Id, ...] | None
    """a unit an applied act started, in the order the command named them; null from a front of an older contract, which does not name it"""
    first: bool | None
    """true when this is the first answer to its ask, false for a replay or a repeated outcome (never left out as false); left out for an unproven act, which records no outcome"""


@dataclass(frozen=True)
class ActRefused:
    """`ActAnswer` whose `outcome` is "refused"."""

    code: str
    """the refusal's code; null for an applied act"""
    transaction: Id
    """the act's transaction, or the first refusal's when the act repeats it; left out for an unproven act, which records none"""
    time: int
    """microseconds, the time of the act; left out for an unproven act"""
    says: str | None
    """what the refusal says; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    next: str | None
    """the refusal's next step; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    units: tuple[Id, ...] | None
    """a unit an applied act made a version of, or a unit or node that breaks the version a refused move goes to; null from a front of an older contract, which does not name it"""
    suggestions: tuple[Suggestion, ...] | None
    """null from a front of an older contract, which does not name it"""
    first: bool | None
    """true when this is the first answer to its ask, false for a replay or a repeated outcome (never left out as false); left out for an unproven act, which records no outcome"""


@dataclass(frozen=True)
class ActRepeated:
    """`ActAnswer` whose `outcome` is "repeated"."""

    code: str
    """the refusal's code; null for an applied act"""
    transaction: Id
    """the act's transaction, or the first refusal's when the act repeats it; left out for an unproven act, which records none"""
    time: int
    """microseconds, the time of the act; left out for an unproven act"""
    says: str | None
    """what the refusal says; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    next: str | None
    """the refusal's next step; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    units: tuple[Id, ...] | None
    """a unit an applied act made a version of, or a unit or node that breaks the version a refused move goes to; null from a front of an older contract, which does not name it"""
    suggestions: tuple[Suggestion, ...] | None
    """null from a front of an older contract, which does not name it"""
    first: bool | None
    """true when this is the first answer to its ask, false for a replay or a repeated outcome (never left out as false); left out for an unproven act, which records no outcome"""
    count: int | None
    """how many attempts the repeated refusal has had, the first refusal counted; left out for an applied act, a first refusal and an unproven act"""
    first_time: int | None
    """microseconds, the writer's time of the first refusal of the history; left out for an applied act, a first refusal and an unproven act"""
    last_time: int | None
    """microseconds, the writer's time of the latest attempt of the history; left out for an applied act, a first refusal and an unproven act"""
    actor: Id | None
    """the agent that made the repeated refusal's attempts; left out for an applied act, a first refusal and an unproven act"""


@dataclass(frozen=True)
class ActUnproven:
    """`ActAnswer` whose `outcome` is "unproven"."""

    code: str
    """the refusal's code; null for an applied act"""
    says: str | None
    """what the refusal says; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    next: str | None
    """the refusal's next step; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it"""


ActAnswer = ActApplied | ActRefused | ActRepeated | ActUnproven
"""The answer of `POST /v1/products/{product}/walls/{wall}/acts`."""


def act_answer_of(fields: Fields) -> ActAnswer:
    said = word_of(fields, "outcome", ("applied", "refused", "repeated", "unproven"))
    if said == "applied":
        return ActApplied(
            transaction=id_of(fields, "transaction"),
            time=fields.number("time"),
            units=ids_of(fields, "units") if fields.has("units") else None,
            started=ids_of(fields, "started") if fields.has("started") else None,
            first=fields.boolean("first") if fields.has("first") else None,
        )
    if said == "refused":
        return ActRefused(
            code=code_of(fields, "code"),
            transaction=id_of(fields, "transaction"),
            time=fields.number("time"),
            says=None if not fields.has("says") or fields.is_null("says") else fields.text("says"),
            next=None if not fields.has("next") or fields.is_null("next") else fields.text("next"),
            units=ids_of(fields, "units") if fields.has("units") else None,
            suggestions=tuple(suggestion_of(each) for each in fields.entries("suggestions")) if fields.has("suggestions") else None,
            first=fields.boolean("first") if fields.has("first") else None,
        )
    if said == "repeated":
        return ActRepeated(
            code=code_of(fields, "code"),
            transaction=id_of(fields, "transaction"),
            time=fields.number("time"),
            says=None if not fields.has("says") or fields.is_null("says") else fields.text("says"),
            next=None if not fields.has("next") or fields.is_null("next") else fields.text("next"),
            units=ids_of(fields, "units") if fields.has("units") else None,
            suggestions=tuple(suggestion_of(each) for each in fields.entries("suggestions")) if fields.has("suggestions") else None,
            first=fields.boolean("first") if fields.has("first") else None,
            count=fields.number("count") if fields.has("count") else None,
            first_time=fields.number("firstTime") if fields.has("firstTime") else None,
            last_time=fields.number("lastTime") if fields.has("lastTime") else None,
            actor=id_of(fields, "actor") if fields.has("actor") else None,
        )
    return ActUnproven(
        code=code_of(fields, "code"),
        says=None if not fields.has("says") or fields.is_null("says") else fields.text("says"),
        next=None if not fields.has("next") or fields.is_null("next") else fields.text("next"),
    )


@dataclass(frozen=True)
class BlockEntry:
    """One of `entries` of `SealedBlock`."""

    table: str
    """the table's name"""
    count: int
    """how many leaves the commit wrote in the table"""
    root: bytes
    """the root of those leaves, 32 bytes"""


def block_entry_of(fields: Fields) -> BlockEntry:
    return BlockEntry(
        table=fields.text("table"),
        count=fields.number("count"),
        root=sized_of(fields, "root", HASH_BYTES),
    )


@dataclass(frozen=True)
class SealedBlock:
    """The `block` of `TransactionOutcome`."""

    wall: Id
    sequence: int
    """the commit's number in the wall, from 1"""
    previous: bytes | None
    """the head of the block before, 32 bytes; left out for the wall's first block"""
    wall_root: bytes
    """the wall's root after the commit, 32 bytes"""
    entries: tuple[BlockEntry, ...]
    head: bytes
    """the block's head, 32 bytes"""


def sealed_block_of(fields: Fields) -> SealedBlock:
    return SealedBlock(
        wall=id_of(fields, "wall"),
        sequence=fields.number("sequence"),
        previous=sized_of(fields, "previous", HASH_BYTES) if fields.has("previous") else None,
        wall_root=sized_of(fields, "wall_root", HASH_BYTES),
        entries=tuple(block_entry_of(each) for each in fields.entries("entries")),
        head=sized_of(fields, "head", HASH_BYTES),
    )


@dataclass(frozen=True)
class CallArgument:
    """One of `arguments` of `ActCall`."""

    name: str
    """the parameter's name"""
    shown: bool
    """true when the value is shown, false when it is personal data, or the wall holds no version in force that says it is not"""
    value: str | None
    """the value as the unit encodes it, base64; null when it is not shown"""
    value_type: int | None
    """the number of the value's type; null when the value is not shown"""


def call_argument_of(fields: Fields) -> CallArgument:
    return CallArgument(
        name=fields.text("name"),
        shown=fields.boolean("shown"),
        value=None if fields.is_null("value") else fields.text("value"),
        value_type=None if fields.is_null("valueType") else fields.number("valueType"),
    )


@dataclass(frozen=True)
class CallUnit:
    """One of `units` of `ActCall`."""

    name: str
    """the unit parameter's name"""
    unit: Id


def call_unit_of(fields: Fields) -> CallUnit:
    return CallUnit(
        name=fields.text("name"),
        unit=id_of(fields, "unit"),
    )


@dataclass(frozen=True)
class ActCall:
    """The `call` of `TransactionOutcome`."""

    arguments: tuple[CallArgument, ...]
    case: str
    """kind (an operation kind was called), generic (the act names unit primitives), unkept (no command is stored with the act) or unread (the stored command does not read back under the kinds the wall holds now)"""
    code: str | None
    """the refusal's code; null unless the case is unread"""
    name: str | None
    """the operation kind's name; null unless the case is kind"""
    units: tuple[CallUnit, ...]
    version: int | None
    """the version called; null unless the case is kind"""


def act_call_of(fields: Fields) -> ActCall:
    return ActCall(
        arguments=tuple(call_argument_of(each) for each in fields.entries("arguments")),
        case=fields.text("case"),
        code=None if fields.is_null("code") else fields.text("code"),
        name=None if fields.is_null("name") else fields.text("name"),
        units=tuple(call_unit_of(each) for each in fields.entries("units")),
        version=None if fields.is_null("version") else fields.number("version"),
    )


@dataclass(frozen=True)
class LeafProof:
    """The `proof` of `ChangedVersion`."""

    index: int
    """the leaf's place among the table's leaves of the commit, from 0"""
    size: int
    """how many leaves the proof's tree holds"""
    path: tuple[bytes, ...]
    """a sibling hash of the path, bottom up, 32 bytes"""


def leaf_proof_of(fields: Fields) -> LeafProof:
    return LeafProof(
        index=fields.number("index"),
        size=fields.number("size"),
        path=siblings_of(fields, "path", HASH_BYTES),
    )


@dataclass(frozen=True)
class ChangedVersion:
    """One of `changed` of `TransactionOutcome`."""

    leaf: bytes
    """the version's leaf, 32 bytes"""
    proof: LeafProof
    unit: Id
    version: int
    """the version's number, from 1"""


def changed_version_of(fields: Fields) -> ChangedVersion:
    return ChangedVersion(
        leaf=sized_of(fields, "leaf", HASH_BYTES),
        proof=leaf_proof_of(fields.object("proof")),
        unit=id_of(fields, "unit"),
        version=fields.number("version"),
    )


@dataclass(frozen=True)
class OutcomeFact:
    """One of `facts` of `TransactionOutcome`."""

    attribute: Id
    line: int
    """the fact's line in its transaction, from 1"""
    stance: Stance
    """the stance's number: asserted or taken back"""
    unit: Id
    value: bytes
    """the value as the unit encodes it; a sensitive value is the sealed bytes its row holds, which the unit's versions open for the wall's own key"""
    value_type: int
    """the number of the value's type"""


def outcome_fact_of(fields: Fields) -> OutcomeFact:
    return OutcomeFact(
        attribute=id_of(fields, "attribute"),
        line=fields.number("line"),
        stance=stance_in(fields, "stance"),
        unit=id_of(fields, "unit"),
        value=bytes_of(fields, "value"),
        value_type=fields.number("valueType"),
    )


@dataclass(frozen=True)
class KindRule:
    """The `rule` of `GrantClause`."""

    left: str
    """the left operand, as words: whose fact or what is read"""
    operator: str
    """the operator: equal, not_equal, less_than, less_than_or_equal, greater_than, greater_than_or_equal, between, overlaps, disjoint, contains, adjacent or implies"""
    right: str
    """the right operand, as words"""
    reads_time: bool
    """true when the rule reads the time of the act, so it is a time guard"""
    form: object
    """the rule in the definitions file's form {left, operator, right}, with fact names where the wall states them and measure ids for holding"""


def kind_rule_of(fields: Fields) -> KindRule:
    return KindRule(
        left=fields.text("left"),
        operator=fields.text("operator"),
        right=fields.text("right"),
        reads_time=fields.boolean("reads_time"),
        form=fields.object("form").to_json(),
    )


@dataclass(frozen=True)
class GrantClause:
    """One of `scope` of `HeldGrant`."""

    at_most: int | None
    """the most the act moves, in minor units; null unless the clause is moves"""
    clause: str
    """kind (every unit the act touches is of the kind), fields (a write states no other fact, a read opens no other), holds (the rule holds for every unit the act starts or changes) or moves (the act moves at most an amount of a measure)"""
    fields: tuple[Id, ...]
    """a fact's attribute, whose name GET /v1/walls/{wall}/kinds shows; none unless the clause is fields"""
    kind: str | None
    """the kind's name; null unless the clause is kind"""
    measure: str | None
    """the measure's id; null unless the clause is moves"""
    rule: KindRule | None


def grant_clause_of(fields: Fields) -> GrantClause:
    return GrantClause(
        at_most=None if fields.is_null("atMost") else fields.number("atMost"),
        clause=fields.text("clause"),
        fields=ids_of(fields, "fields"),
        kind=None if fields.is_null("kind") else fields.text("kind"),
        measure=None if fields.is_null("measure") else fields.text("measure"),
        rule=kind_rule_of(fields.object("rule")) if fields.has("rule") else None,
    )


@dataclass(frozen=True)
class HeldGrant:
    """The `grant` of `TransactionOutcome`."""

    grant: Id
    open: bool
    """true when the scope has no clause and limits nothing, false when every clause listed must hold"""
    operation: str
    """the operation the grant grants, such as start, state, join, move or read"""
    scope: tuple[GrantClause, ...]


def held_grant_of(fields: Fields) -> HeldGrant:
    return HeldGrant(
        grant=id_of(fields, "grant"),
        open=fields.boolean("open"),
        operation=fields.text("operation"),
        scope=tuple(grant_clause_of(each) for each in fields.entries("scope")),
    )


@dataclass(frozen=True)
class OutcomeMembership:
    """One of `memberships` of `TransactionOutcome`."""

    count_after: int
    """how many members the node had after the row"""
    joined: bool
    """true when the act joined the member, false when it took it out"""
    member: Id
    node: Id


def outcome_membership_of(fields: Fields) -> OutcomeMembership:
    return OutcomeMembership(
        count_after=fields.number("countAfter"),
        joined=fields.boolean("joined"),
        member=id_of(fields, "member"),
        node=id_of(fields, "node"),
    )


@dataclass(frozen=True)
class OutcomeMove:
    """One of `moved` of `TransactionOutcome`."""

    amount: int
    """the line's amount in minor units: above zero when the holding rose, below when it fell"""
    balance: int
    """the holding's balance after the line, in minor units"""
    measure: Id
    unit: Id


def outcome_move_of(fields: Fields) -> OutcomeMove:
    return OutcomeMove(
        amount=fields.number("amount"),
        balance=fields.number("balance"),
        measure=id_of(fields, "measure"),
        unit=id_of(fields, "unit"),
    )


@dataclass(frozen=True)
class TransactionOutcome:
    """The answer of `GET /v1/products/{product}/walls/{wall}/outcomes/{transaction}`."""

    transaction: Id
    outcome: Literal["applied", "refused"]
    """applied or refused"""
    code: str | None
    """the refusal's code; null for an applied act"""
    reason: str
    """the reason the act states"""
    time: int
    """microseconds, the time of the act"""
    trigger: Id
    agent: Id
    action: Id
    block: SealedBlock | None
    call: ActCall | None
    changed: tuple[ChangedVersion, ...]
    facts: tuple[OutcomeFact, ...]
    grant: HeldGrant | None
    grants: tuple[HeldGrant, ...]
    key: Id | None
    """the key whose proof signed the trigger; null for an act a kind caused"""
    key_name: str | None
    """the signing key's actor name; null for a caused act or a key begun before keys carried metadata"""
    kind: str
    """the name of the kind the transaction is realized under"""
    kind_version: int
    """the version of that kind the act ran under"""
    leaf: bytes
    """the transaction's leaf, 32 bytes"""
    level: str | None
    """the level the act entered by; null when it wrote no act node"""
    memberships: tuple[OutcomeMembership, ...]
    moved: tuple[OutcomeMove, ...]
    narrowed: bool
    """true when the reader's read grant does not reach the whole wall: call and grants are left out, and changed, facts, memberships and moved hold only what the grant reaches"""
    next: str | None
    """the refusal's next step; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    operation: str | None
    """the operation the act called, such as start, state, join or move; null when its content was not one operation"""
    operations: tuple[str, ...]
    """every unit operation the act called, in ascending order; empty when it called none"""
    role: str | None
    """the signing key's role; null for a caused act or a key begun before keys carried metadata"""
    says: str | None
    """what the refusal says; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    tag: str | None
    """the signing key's actor tag; null for a caused act or a key begun before keys carried metadata"""


def transaction_outcome_of(fields: Fields) -> TransactionOutcome:
    return TransactionOutcome(
        transaction=id_of(fields, "transaction"),
        outcome=word_of(fields, "outcome", ("applied", "refused")),
        code=None if fields.is_null("code") else code_of(fields, "code"),
        reason=fields.text("reason"),
        time=fields.number("time"),
        trigger=id_of(fields, "trigger"),
        agent=id_of(fields, "agent"),
        action=id_of(fields, "action"),
        block=sealed_block_of(fields.object("block")) if fields.has("block") else None,
        call=act_call_of(fields.object("call")) if fields.has("call") else None,
        changed=tuple(changed_version_of(each) for each in fields.entries("changed")),
        facts=tuple(outcome_fact_of(each) for each in fields.entries("facts")),
        grant=held_grant_of(fields.object("grant")) if fields.has("grant") else None,
        grants=tuple(held_grant_of(each) for each in fields.entries("grants")),
        key=id_of(fields, "key") if fields.has("key") else None,
        key_name=None if fields.is_null("key_name") else fields.text("key_name"),
        kind=fields.text("kind"),
        kind_version=fields.number("kindVersion"),
        leaf=sized_of(fields, "leaf", HASH_BYTES),
        level=None if fields.is_null("level") else fields.text("level"),
        memberships=tuple(outcome_membership_of(each) for each in fields.entries("memberships")),
        moved=tuple(outcome_move_of(each) for each in fields.entries("moved")),
        narrowed=fields.boolean("narrowed"),
        next=None if not fields.has("next") or fields.is_null("next") else fields.text("next"),
        operation=None if fields.is_null("operation") else fields.text("operation"),
        operations=tuple(fields.texts("operations")),
        role=None if fields.is_null("role") else fields.text("role"),
        says=None if not fields.has("says") or fields.is_null("says") else fields.text("says"),
        tag=None if fields.is_null("tag") else fields.text("tag"),
    )


@dataclass(frozen=True)
class AppliedAct:
    """One of `applied` of `DeployAnswer`."""

    wall: Id
    transaction: Id
    first: bool | None
    """true when this is the first answer to the act's ask, false when the outcome replayed; null from a front of an older contract, which does not name it"""


def applied_act_of(fields: Fields) -> AppliedAct:
    return AppliedAct(
        wall=id_of(fields, "wall"),
        transaction=id_of(fields, "transaction"),
        first=fields.boolean("first") if fields.has("first") else None,
    )


@dataclass(frozen=True)
class KindEnd:
    """One of `ending` of `KindEnds`."""

    kind: str
    """the kind's name"""
    life: Literal["deprecated", "retired"]
    """deprecated until its end comes, retired from then on"""
    ends: int
    """microseconds, when the kind retires, or when it retired"""


def kind_end_of(fields: Fields) -> KindEnd:
    return KindEnd(
        kind=fields.text("kind"),
        life=word_of(fields, "life", ("deprecated", "retired")),
        ends=fields.number("ends"),
    )


@dataclass(frozen=True)
class KindEnds:
    """The `kind_ends` of `DeployAnswer`."""

    ending: tuple[KindEnd, ...]
    left_out: tuple[str, ...]
    """a kind in force on the wall that the file does not hold: a deploy whose caller signs the step deprecates it"""


def kind_ends_of(fields: Fields) -> KindEnds:
    return KindEnds(
        ending=tuple(kind_end_of(each) for each in fields.entries("ending")),
        left_out=tuple(fields.texts("left_out")),
    )


@dataclass(frozen=True)
class DeclareFacts:
    """`Step` whose `act` is "declare_facts"."""

    wall: Id
    project: Id
    reason: str
    """the reason the act is signed with"""
    attributes: tuple[Id, ...]
    """an attribute or a measure a declare_facts declares"""


@dataclass(frozen=True)
class DeclareKind:
    """`Step` whose `act` is "declare_kind"."""

    wall: Id
    project: Id
    reason: str
    """the reason the act is signed with"""
    kind: str
    """the kind a declare_kind or a move carries, or a deprecate or a keep names"""
    version: int
    """the version of the kind a declare_kind or a move carries"""
    class_number: int
    """the number of the kind's class"""
    body: bytes
    """the kind version's body as its class's codec writes it"""


@dataclass(frozen=True)
class Move:
    """`Step` whose `act` is "move"."""

    wall: Id
    project: Id
    reason: str
    """the reason the act is signed with"""
    kind: str
    """the kind a declare_kind or a move carries, or a deprecate or a keep names"""
    version: int
    """the version of the kind a declare_kind or a move carries"""
    class_number: int
    """the number of the kind's class"""
    body: bytes
    """the kind version's body as its class's codec writes it"""
    declaring: bytes
    """the project's sealed declaring act of the version, which a move carries; empty for the other steps"""


@dataclass(frozen=True)
class DeprecateKind:
    """`Step` whose `act` is "deprecate"."""

    wall: Id
    project: Id
    reason: str
    """the reason the act is signed with"""
    kind: str
    """the kind a declare_kind or a move carries, or a deprecate or a keep names"""


@dataclass(frozen=True)
class KeepKind:
    """`Step` whose `act` is "keep"."""

    wall: Id
    project: Id
    reason: str
    """the reason the act is signed with"""
    kind: str
    """the kind a declare_kind or a move carries, or a deprecate or a keep names"""


Step = DeclareFacts | DeclareKind | Move | DeprecateKind | KeepKind
"""One of `next` of `DeployAnswer`."""


def step_of(fields: Fields) -> Step:
    said = word_of(fields, "act", ("declare_facts", "declare_kind", "move", "deprecate", "keep"))
    if said == "declare_facts":
        return DeclareFacts(
            wall=id_of(fields, "wall"),
            project=id_of(fields, "project"),
            reason=fields.text("reason"),
            attributes=ids_of(fields, "attributes"),
        )
    if said == "declare_kind":
        return DeclareKind(
            wall=id_of(fields, "wall"),
            project=id_of(fields, "project"),
            reason=fields.text("reason"),
            kind=fields.text("kind"),
            version=fields.number("version"),
            class_number=fields.number("class"),
            body=bytes_of(fields, "body"),
        )
    if said == "move":
        return Move(
            wall=id_of(fields, "wall"),
            project=id_of(fields, "project"),
            reason=fields.text("reason"),
            kind=fields.text("kind"),
            version=fields.number("version"),
            class_number=fields.number("class"),
            body=bytes_of(fields, "body"),
            declaring=bytes_of(fields, "declaring"),
        )
    if said == "deprecate":
        return DeprecateKind(
            wall=id_of(fields, "wall"),
            project=id_of(fields, "project"),
            reason=fields.text("reason"),
            kind=fields.text("kind"),
        )
    return KeepKind(
        wall=id_of(fields, "wall"),
        project=id_of(fields, "project"),
        reason=fields.text("reason"),
        kind=fields.text("kind"),
    )


@dataclass(frozen=True)
class UnitsUnrecorded:
    """The `unrecorded` of `MoveRefused`."""

    says: str
    """that units break the version moved to, that the refusal's record does not hold which, and how to have them named"""


def units_unrecorded_of(fields: Fields) -> UnitsUnrecorded:
    return UnitsUnrecorded(
        says=fields.text("says"),
    )


@dataclass(frozen=True)
class MoveRefused:
    """The `refused` of `DeployAnswer`."""

    wall: Id
    code: str
    """the refusal's code"""
    transaction: Id
    units: tuple[Id, ...]
    """a unit or node of the wall that breaks the version moved to, in the order of their ids"""
    says: str | None
    """what the refusal says; null for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    next: str | None
    """the refusal's next step; null for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    suggestions: tuple[Suggestion, ...] | None
    """null from a front of an older contract, which does not name it"""
    unrecorded: UnitsUnrecorded | None
    first: bool | None
    """true when this is the first answer to the act's ask, false for a repeated refusal; null from a front of an older contract, which does not name it"""
    count: int | None
    """how many attempts the repeated refusal has had, the first refusal counted; left out for a first refusal"""
    first_time: int | None
    """microseconds, the writer's time of the first refusal of the history; left out for a first refusal"""
    last_time: int | None
    """microseconds, the writer's time of the latest attempt of the history; left out for a first refusal"""
    actor: Id | None
    """the agent that made the repeated refusal's attempts; left out for a first refusal"""


def move_refused_of(fields: Fields) -> MoveRefused:
    return MoveRefused(
        wall=id_of(fields, "wall"),
        code=fields.text("code"),
        transaction=id_of(fields, "transaction"),
        units=ids_of(fields, "units"),
        says=None if not fields.has("says") or fields.is_null("says") else fields.text("says"),
        next=None if not fields.has("next") or fields.is_null("next") else fields.text("next"),
        suggestions=tuple(suggestion_of(each) for each in fields.entries("suggestions")) if fields.has("suggestions") else None,
        unrecorded=units_unrecorded_of(fields.object("unrecorded")) if fields.has("unrecorded") else None,
        first=fields.boolean("first") if fields.has("first") else None,
        count=fields.number("count") if fields.has("count") else None,
        first_time=fields.number("firstTime") if fields.has("firstTime") else None,
        last_time=fields.number("lastTime") if fields.has("lastTime") else None,
        actor=id_of(fields, "actor") if fields.has("actor") else None,
    )


@dataclass(frozen=True)
class NoDeployRefusal:
    """`DeployAnswer` holds no `refused`."""


DeployRefusal = NoDeployRefusal | MoveRefused


@dataclass(frozen=True)
class DeployAnswer:
    """The answer of `POST /v1/products/{product}/walls/{wall}/deploy`."""

    project: Id
    wall: Id
    environment: Target
    """the environment moved: sandbox or production"""
    applied: tuple[AppliedAct, ...]
    refusal: DeployRefusal
    sealing: tuple[str, ...]
    """a kind whose declaring act is not yet signed: ask again shortly"""
    next: tuple[Step, ...]
    done: bool
    """true when the wall holds the file's version of every kind and nothing is left to sign"""
    kind_ends: KindEnds | None


def deploy_answer_of(fields: Fields) -> DeployAnswer:
    return DeployAnswer(
        project=id_of(fields, "project"),
        wall=id_of(fields, "wall"),
        environment=word_of(fields, "environment", ("sandbox", "production")),
        applied=tuple(applied_act_of(each) for each in fields.entries("applied")),
        refusal=move_refused_of(fields.object("refused")) if fields.has("refused") else NoDeployRefusal(),
        sealing=tuple(fields.texts("sealing")),
        next=tuple(step_of(each) for each in fields.entries("next")),
        done=fields.boolean("done"),
        kind_ends=kind_ends_of(fields.object("kind_ends")) if fields.has("kind_ends") else None,
    )


@dataclass(frozen=True)
class Translation:
    """The answer of `POST /v1/products/{product}/walls/{wall}/acts/named`."""

    body: str
    """the body with every name an attribute and every start's version stated, as the exact text to sign and post to the acts route"""
    hash: bytes
    """the 32 bytes the act's claim signs: the hash of the body's exact bytes"""


def translation_of(fields: Fields) -> Translation:
    return Translation(
        body=fields.text("body"),
        hash=sized_of(fields, "hash", HASH_BYTES),
    )


@dataclass(frozen=True)
class StatedFact:
    """`NamedFactState` whose `stated` is true."""

    name: str
    """the fact's name as it was asked"""
    value: FactValue
    """the value as the unit encodes it, empty when the fact is not stated"""
    transaction: Id
    """the transaction that stated the fact, empty when the fact is not stated"""


@dataclass(frozen=True)
class UnstatedFact:
    """`NamedFactState` whose `stated` is false."""

    name: str
    """the fact's name as it was asked"""


NamedFactState = StatedFact | UnstatedFact
"""One of `facts` of `NamedUnit`."""


def named_fact_state_of(fields: Fields) -> NamedFactState:
    said = fields.boolean("stated")
    if said is True:
        return StatedFact(
            name=fields.text("name"),
            value=fact_of(fields, "value_type", "value"),
            transaction=id_of(fields, "transaction"),
        )
    return UnstatedFact(
        name=fields.text("name"),
    )


@dataclass(frozen=True)
class Holding:
    """One of `holdings` of `NamedUnit`."""

    measure: Id
    balance: int
    """the unit's balance in the measure, whole minor units, after the last transaction that moved value in it"""
    transaction: Id


def holding_of(fields: Fields) -> Holding:
    return Holding(
        measure=id_of(fields, "measure"),
        balance=fields.number("balance"),
        transaction=id_of(fields, "transaction"),
    )


@dataclass(frozen=True)
class LinkedUnit:
    """One of `links` of `NamedUnit`."""

    field: str
    """the name of the link the kind declares"""
    unit: Id
    node: Id


def linked_unit_of(fields: Fields) -> LinkedUnit:
    return LinkedUnit(
        field=fields.text("field"),
        unit=id_of(fields, "unit"),
        node=id_of(fields, "node"),
    )


@dataclass(frozen=True)
class NamedVersionFact:
    """One of `facts` of `NamedVersion`."""

    name: str
    """the fact's name as it was asked"""
    value: FactValue
    """the value as the unit encodes it"""
    stance: Stance
    """the stance's number: asserted or taken back"""
    line: int
    """the fact's line in its transaction, from 1"""


def named_version_fact_of(fields: Fields) -> NamedVersionFact:
    return NamedVersionFact(
        name=fields.text("name"),
        value=fact_of(fields, "value_type", "value"),
        stance=stance_in(fields, "stance"),
        line=fields.number("line"),
    )


@dataclass(frozen=True)
class NamedVersion:
    """One of `versions` of `NamedUnit`."""

    version: int
    """the version's number, from 1"""
    transaction: Id
    time: int
    """microseconds, the time the version was made"""
    facts: tuple[NamedVersionFact, ...]


def named_version_of(fields: Fields) -> NamedVersion:
    return NamedVersion(
        version=fields.number("version"),
        transaction=id_of(fields, "transaction"),
        time=fields.number("time"),
        facts=tuple(named_version_fact_of(each) for each in fields.entries("facts")),
    )


@dataclass(frozen=True)
class NamedUnit:
    """The answer of `POST /v1/products/{product}/walls/{wall}/units/{unit}/named`."""

    unit: Id
    kind: str
    """the name of the kind the unit is realized under"""
    kind_version: int
    """the version of that kind the unit is pinned to"""
    facts: tuple[NamedFactState, ...]
    versions: tuple[NamedVersion, ...]
    holdings: tuple[Holding, ...]
    links: tuple[LinkedUnit, ...]


def named_unit_of(fields: Fields) -> NamedUnit:
    return NamedUnit(
        unit=id_of(fields, "unit"),
        kind=fields.text("kind"),
        kind_version=fields.number("kind_version"),
        facts=tuple(named_fact_state_of(each) for each in fields.entries("facts")),
        versions=tuple(named_version_of(each) for each in fields.entries("versions")),
        holdings=tuple(holding_of(each) for each in fields.entries("holdings")),
        links=tuple(linked_unit_of(each) for each in fields.entries("links")),
    )


@dataclass(frozen=True)
class MemberChange:
    """One of `changes` of `NodeMember`."""

    transaction: Id
    time: int
    """microseconds, the transaction's time"""
    line: int
    """the row's line in its transaction, from 1"""
    joined: bool
    """true for a join row, false for a leave row"""
    sequence: int
    """the row's place among the rows of its node and member, from 1"""
    place: int
    """the row's place among the rows of its node, from 1"""
    count_after: int
    """how many members the node has after the row"""


def member_change_of(fields: Fields) -> MemberChange:
    return MemberChange(
        transaction=id_of(fields, "transaction"),
        time=fields.number("time"),
        line=fields.number("line"),
        joined=fields.boolean("joined"),
        sequence=fields.number("sequence"),
        place=fields.number("place"),
        count_after=fields.number("count_after"),
    )


@dataclass(frozen=True)
class NodeMember:
    """One of `members` of `NodeMembers`."""

    atom: str
    """the member's atom: record, trigger, action, transaction or node"""
    member: Id
    current: bool
    """true when the member's last row is a join"""
    changes: tuple[MemberChange, ...]


def node_member_of(fields: Fields) -> NodeMember:
    return NodeMember(
        atom=fields.text("atom"),
        member=id_of(fields, "member"),
        current=fields.boolean("current"),
        changes=tuple(member_change_of(each) for each in fields.entries("changes")),
    )


@dataclass(frozen=True)
class NodeMembers:
    """The answer of `GET /v1/products/{product}/walls/{wall}/nodes/{node}/members`."""

    node: Id
    kind: str
    """the name of the kind the node is realized under"""
    version: int
    """the version of that kind"""
    members: tuple[NodeMember, ...]


def node_members_of(fields: Fields) -> NodeMembers:
    return NodeMembers(
        node=id_of(fields, "node"),
        kind=fields.text("kind"),
        version=fields.number("version"),
        members=tuple(node_member_of(each) for each in fields.entries("members")),
    )


@dataclass(frozen=True)
class KindUnit:
    """One of `units` of `KindUnits`."""

    unit: Id
    kind: str
    """the name of the kind the unit is realized under"""
    version: int
    """the version of that kind the unit is pinned to"""
    transaction: Id
    started_at: int
    """microseconds, the time of the act that started the unit"""


def kind_unit_of(fields: Fields) -> KindUnit:
    return KindUnit(
        unit=id_of(fields, "unit"),
        kind=fields.text("kind"),
        version=fields.number("version"),
        transaction=id_of(fields, "transaction"),
        started_at=fields.number("startedAt"),
    )


@dataclass(frozen=True)
class KindUnits:
    """The answer of `GET /v1/products/{product}/walls/{wall}/units`."""

    kind: str
    """the name of the kind asked for"""
    units: tuple[KindUnit, ...]


def kind_units_of(fields: Fields) -> KindUnits:
    return KindUnits(
        kind=fields.text("kind"),
        units=tuple(kind_unit_of(each) for each in fields.entries("units")),
    )


@dataclass(frozen=True)
class Page(KindUnits):
    """The answer of a page of `GET /v1/products/{product}/walls/{wall}/units`."""

    next: str | None
    """the cursor to send as `after` for the next page, empty on the last page"""


def page_of(fields: Fields) -> Page:
    return Page(
        kind=fields.text("kind"),
        units=tuple(kind_unit_of(each) for each in fields.entries("units")),
        next=cursor_of(fields, "next"),
    )


@dataclass(frozen=True)
class KindCount:
    """One of `kinds` of `UnitCounts`."""

    kind: str
    """the kind's name"""
    units: int
    """how many units of the kind the read grant reaches"""


def kind_count_of(fields: Fields) -> KindCount:
    return KindCount(
        kind=fields.text("kind"),
        units=fields.number("units"),
    )


@dataclass(frozen=True)
class UnitCounts:
    """The answer of `GET /v1/products/{product}/walls/{wall}/units/count`."""

    kinds: tuple[KindCount, ...]
    total: int
    """how many units of the kinds listed the read grant reaches"""


def unit_counts_of(fields: Fields) -> UnitCounts:
    return UnitCounts(
        kinds=tuple(kind_count_of(each) for each in fields.entries("kinds")),
        total=fields.number("total"),
    )


@dataclass(frozen=True)
class VersionFact:
    """One of `facts` of `UnitVersion`."""

    name: str | None
    """the fact's name as the declaring act stated it; null for a fact declared before names were stated, never a guess"""
    attribute: Id
    line: int
    """the fact's line in its transaction, from 1"""
    value_type: int
    """the number of the value's type"""
    value: FactValue
    """the value as the unit encodes it"""
    stance: Stance
    """the stance's number: asserted or taken back"""


def version_fact_of(fields: Fields) -> VersionFact:
    return VersionFact(
        name=None if fields.is_null("name") else fields.text("name"),
        attribute=id_of(fields, "attribute"),
        line=fields.number("line"),
        value_type=fields.number("value_type"),
        value=fact_of(fields, "value_type", "value"),
        stance=stance_in(fields, "stance"),
    )


@dataclass(frozen=True)
class UnitVersion:
    """One of `versions` of `UnitVersions`."""

    version: int
    """the version's number, from 1"""
    transaction: Id
    time: int
    """microseconds, the time the version was made"""
    facts: tuple[VersionFact, ...]


def unit_version_of(fields: Fields) -> UnitVersion:
    return UnitVersion(
        version=fields.number("version"),
        transaction=id_of(fields, "transaction"),
        time=fields.number("time"),
        facts=tuple(version_fact_of(each) for each in fields.entries("facts")),
    )


@dataclass(frozen=True)
class UnitVersions:
    """The answer of `GET /v1/products/{product}/walls/{wall}/units/{unit}/versions`."""

    unit: Id
    kind: str
    """the name of the kind the unit is realized under"""
    kind_version: int
    """the version of that kind the unit is pinned to"""
    versions: tuple[UnitVersion, ...]


def unit_versions_of(fields: Fields) -> UnitVersions:
    return UnitVersions(
        unit=id_of(fields, "unit"),
        kind=fields.text("kind"),
        kind_version=fields.number("kind_version"),
        versions=tuple(unit_version_of(each) for each in fields.entries("versions")),
    )


@dataclass(frozen=True)
class FactLimits:
    """The `limits` of `KindFact`."""

    allowed: tuple[str, ...]
    """a value a text is limited to; none when any value its format and length admit is allowed"""
    format: tuple[str, ...]
    """a character class a text admits: digit, letter, space, punctuation, line_break, tab, symbol, mark or unicode_punctuation; none for another type"""
    high: int
    """the high limit, as the low one"""
    low: int
    """the low limit as the declaration holds it: a time's micros, an amount's minor units, a length or a number"""
    scale: int | None
    """the digits after the point a decimal holds; left out for another type"""


def fact_limits_of(fields: Fields) -> FactLimits:
    return FactLimits(
        allowed=tuple(fields.texts("allowed")),
        format=tuple(fields.texts("format")),
        high=fields.number("high"),
        low=fields.number("low"),
        scale=fields.number("scale") if fields.has("scale") else None,
    )


@dataclass(frozen=True)
class KindFact:
    """One of `facts` of `HeldKind`."""

    attribute: Id
    name: str | None
    """the fact's name as the declaring act stated it; null for a fact declared before names were stated, never a guess"""
    sensitive: bool
    """true when the fact is personal data, false when it is not"""
    type: str | None
    """the declared type: time, amount, text, number, decimal, yes_no or bytes; null when the wall holds no declaration"""
    limits: FactLimits | None
    required: bool | None
    """true when a start must state the fact; left out when the wall holds no declaration"""
    unique: str | None
    """how the fact is held unique among its kind's units: exact or ignoring_case; null when it is not unique"""


def kind_fact_of(fields: Fields) -> KindFact:
    return KindFact(
        attribute=id_of(fields, "attribute"),
        name=None if fields.is_null("name") else fields.text("name"),
        sensitive=fields.boolean("sensitive"),
        type=None if fields.is_null("type") else fields.text("type"),
        limits=fact_limits_of(fields.object("limits")) if fields.has("limits") else None,
        required=fields.boolean("required") if fields.has("required") else None,
        unique=None if fields.is_null("unique") else fields.text("unique"),
    )


@dataclass(frozen=True)
class CountBody:
    """The `per_member` of `PairBody`."""

    lowest: int
    """the fewest the count allows"""
    highest: int | None
    """the most the count allows; left out when there is no upper bound"""


def count_body_of(fields: Fields) -> CountBody:
    return CountBody(
        lowest=fields.number("lowest"),
        highest=fields.number("highest") if fields.has("highest") else None,
    )


@dataclass(frozen=True)
class PairBody:
    """One of `counts` of `NodeBody`."""

    node_state: str
    """the state of the node"""
    member_state: str
    """the state of the member"""
    per_node: CountBody
    per_member: CountBody


def pair_body_of(fields: Fields) -> PairBody:
    return PairBody(
        node_state=fields.text("node_state"),
        member_state=fields.text("member_state"),
        per_node=count_body_of(fields.object("per_node")),
        per_member=count_body_of(fields.object("per_member")),
    )


@dataclass(frozen=True)
class NodeBody:
    """The `node` of `HeldKind`."""

    access: str
    """open when a primitive act may change the kind's nodes and members, closed when only an operation may"""
    state: Id
    counts: tuple[PairBody, ...]
    direction: str
    """flat: every member of a node is alike; nested: one member sits in the outer node beside the inner node"""
    duplicates: str
    """allowed: two nodes may hold the same members; refused: no two nodes hold exactly the same members"""
    inner: str | None
    """the kind of a nested kind's inner node, as its declaration names it; null for a flat kind"""
    member_states: tuple[str, ...]
    """a state a member of a node of the kind may be in"""
    node_states: tuple[str, ...]
    """a state a node of the kind may be in"""
    pairs: str
    """any: a pair of members may share any number of nodes; once: a pair joins once"""
    rules: tuple[KindRule, ...]


def node_body_of(fields: Fields) -> NodeBody:
    return NodeBody(
        access=fields.text("access"),
        state=id_of(fields, "state"),
        counts=tuple(pair_body_of(each) for each in fields.entries("counts")),
        direction=fields.text("direction"),
        duplicates=fields.text("duplicates"),
        inner=None if fields.is_null("inner") else fields.text("inner"),
        member_states=tuple(fields.texts("member_states")),
        node_states=tuple(fields.texts("node_states")),
        pairs=fields.text("pairs"),
        rules=tuple(kind_rule_of(each) for each in fields.entries("rules")),
    )


@dataclass(frozen=True)
class ExpansionStep:
    """One of `expansion` of `OperationBody`."""

    step: str
    """what the step does as the definitions file names it: start, join, join_named, state, retract, leave, transfer or join_into"""
    says: str
    """the step as words: the unit or node it names and each fact with the parameter that gives its value"""
    fields: object
    """the step's fields in the definitions file's form, with fact names where the wall states them and the measure id for a transfer's currency"""


def expansion_step_of(fields: Fields) -> ExpansionStep:
    return ExpansionStep(
        step=fields.text("step"),
        says=fields.text("says"),
        fields=fields.object("fields").to_json(),
    )


@dataclass(frozen=True)
class KindParameter:
    """One of `parameters` of `OperationBody`."""

    name: str
    """the parameter's name"""
    holds: str
    """a fact's type, or unit of and the name of the kind the argument must be a unit of"""


def kind_parameter_of(fields: Fields) -> KindParameter:
    return KindParameter(
        name=fields.text("name"),
        holds=fields.text("holds"),
    )


@dataclass(frozen=True)
class OperationBody:
    """The `operation` of `HeldKind`."""

    parameters: tuple[KindParameter, ...]
    expansion: tuple[ExpansionStep, ...]
    guards: tuple[KindRule, ...]


def operation_body_of(fields: Fields) -> OperationBody:
    return OperationBody(
        parameters=tuple(kind_parameter_of(each) for each in fields.entries("parameters")),
        expansion=tuple(expansion_step_of(each) for each in fields.entries("expansion")),
        guards=tuple(kind_rule_of(each) for each in fields.entries("guards")),
    )


@dataclass(frozen=True)
class Transition:
    """One of `steps` of `RecordBody`."""

    from_: str
    """the state the step leaves"""
    to: str
    """the state the step reaches"""


def transition_of(fields: Fields) -> Transition:
    return Transition(
        from_=fields.text("from"),
        to=fields.text("to"),
    )


@dataclass(frozen=True)
class ValueBody:
    """The `value` of `RecordBody`."""

    measures: tuple[Id, ...]
    """a measure the units may hold value in"""
    owe: str
    """allowed or refused: whether a unit may go below zero"""
    hold: str
    """allowed or refused: whether a unit may go above zero"""


def value_body_of(fields: Fields) -> ValueBody:
    return ValueBody(
        measures=ids_of(fields, "measures"),
        owe=fields.text("owe"),
        hold=fields.text("hold"),
    )


@dataclass(frozen=True)
class RecordBody:
    """The `record` of `HeldKind`."""

    access: str
    """open when a primitive act may change the kind's units, closed when only an operation may"""
    state: Id
    first: str
    """the state a unit starts in"""
    steps: tuple[Transition, ...]
    rules: tuple[KindRule, ...]
    value: ValueBody | None


def record_body_of(fields: Fields) -> RecordBody:
    return RecordBody(
        access=fields.text("access"),
        state=id_of(fields, "state"),
        first=fields.text("first"),
        steps=tuple(transition_of(each) for each in fields.entries("steps")),
        rules=tuple(kind_rule_of(each) for each in fields.entries("rules")),
        value=value_body_of(fields.object("value")) if fields.has("value") else None,
    )


@dataclass(frozen=True)
class KindEffect:
    """One of `effects` of `TransactionBody`."""

    effect: str
    """value, fact or membership"""
    number: int
    """the effect's number"""


def kind_effect_of(fields: Fields) -> KindEffect:
    return KindEffect(
        effect=fields.text("effect"),
        number=fields.number("number"),
    )


@dataclass(frozen=True)
class TransactionBody:
    """The `transaction_kind` of `HeldKind`."""

    atomicity: str
    """whole: an act is applied whole or refused whole"""
    effects: tuple[KindEffect, ...]


def transaction_body_of(fields: Fields) -> TransactionBody:
    return TransactionBody(
        atomicity=fields.text("atomicity"),
        effects=tuple(kind_effect_of(each) for each in fields.entries("effects")),
    )


@dataclass(frozen=True)
class HeldKind:
    """One of `kinds` of `OrganizationKinds`."""

    class_number: int
    """the class's number"""
    class_name: str
    """the class: entity, membership, operation, transaction, agent or trigger"""
    name: str
    """the kind's name"""
    version: int
    """the version in force"""
    transaction: Id
    carried: str
    """declared when the wall's own act declared the version, moved when the act moved the wall to the project's version"""
    facts: tuple[KindFact, ...]
    end: KindEnd | None
    node: NodeBody | None
    operation: OperationBody | None
    record: RecordBody | None
    transaction_kind: TransactionBody | None


def held_kind_of(fields: Fields) -> HeldKind:
    return HeldKind(
        class_number=fields.number("class"),
        class_name=fields.text("class_name"),
        name=fields.text("name"),
        version=fields.number("version"),
        transaction=id_of(fields, "transaction"),
        carried=fields.text("carried"),
        facts=tuple(kind_fact_of(each) for each in fields.entries("facts")),
        end=kind_end_of(fields.object("end")) if fields.has("end") else None,
        node=node_body_of(fields.object("node")) if fields.has("node") else None,
        operation=operation_body_of(fields.object("operation")) if fields.has("operation") else None,
        record=record_body_of(fields.object("record")) if fields.has("record") else None,
        transaction_kind=transaction_body_of(fields.object("transaction_kind")) if fields.has("transaction_kind") else None,
    )


@dataclass(frozen=True)
class OrganizationKinds:
    """The answer of `GET /v1/products/{product}/walls/{wall}/kinds`."""

    wall: Id
    kinds: tuple[HeldKind, ...]


def organization_kinds_of(fields: Fields) -> OrganizationKinds:
    return OrganizationKinds(
        wall=id_of(fields, "wall"),
        kinds=tuple(held_kind_of(each) for each in fields.entries("kinds")),
    )


@dataclass(frozen=True)
class SignedHead:
    """The answer of `GET /v1/products/{product}/walls/{wall}/heads/{number}`."""

    wall: Id
    number: int
    """the commit's number in the wall, from 1"""
    head: bytes
    """the head of the commit's block, 32 bytes"""
    signature: bytes
    """the Ed25519 signature over the wall, the number and the head, 64 bytes"""


def signed_head_of(fields: Fields) -> SignedHead:
    return SignedHead(
        wall=id_of(fields, "wall"),
        number=fields.number("number"),
        head=sized_of(fields, "head", HASH_BYTES),
        signature=sized_of(fields, "signature", SIGNATURE_BYTES),
    )


@dataclass(frozen=True)
class SealedFact:
    """One of `facts` of `SealedAction`."""

    attribute: Id
    value_type: int
    """the number of the value's type"""
    value: bytes
    """the value as the unit encodes it"""


def sealed_fact_of(fields: Fields) -> SealedFact:
    return SealedFact(
        attribute=id_of(fields, "attribute"),
        value_type=fields.number("value_type"),
        value=bytes_of(fields, "value"),
    )


@dataclass(frozen=True)
class SealedAction:
    """The `action` of `KindDeclaring`."""

    id: Id
    trigger: Id
    node: Id
    time: int
    """microseconds, the time of the act"""
    kind: str
    """the name of the kind the action is realized under"""
    kind_version: int
    """the version of that kind"""
    leaf: bytes
    """the action's leaf, 32 bytes"""
    facts: tuple[SealedFact, ...]


def sealed_action_of(fields: Fields) -> SealedAction:
    return SealedAction(
        id=id_of(fields, "id"),
        trigger=id_of(fields, "trigger"),
        node=id_of(fields, "node"),
        time=fields.number("time"),
        kind=fields.text("kind"),
        kind_version=fields.number("kind_version"),
        leaf=sized_of(fields, "leaf", HASH_BYTES),
        facts=tuple(sealed_fact_of(each) for each in fields.entries("facts")),
    )


@dataclass(frozen=True)
class KindDeclaring:
    """The answer of `GET /v1/products/{product}/walls/{wall}/kinds/{kind}/declaring`."""

    wall: Id
    kind: str
    """the name of the kind asked for"""
    version: int
    """the version of the kind in force"""
    transaction: Id
    action: SealedAction
    block: SealedBlock
    proof: LeafProof
    signature: bytes
    """the sealer's Ed25519 signature of the block's head, 64 bytes"""
    encoded: bytes
    """the whole sealed act as the record writes it, which a wall carries to be founded or moved under the project"""


def kind_declaring_of(fields: Fields) -> KindDeclaring:
    return KindDeclaring(
        wall=id_of(fields, "wall"),
        kind=fields.text("kind"),
        version=fields.number("version"),
        transaction=id_of(fields, "transaction"),
        action=sealed_action_of(fields.object("action")),
        block=sealed_block_of(fields.object("block")),
        proof=leaf_proof_of(fields.object("proof")),
        signature=sized_of(fields, "signature", SIGNATURE_BYTES),
        encoded=bytes_of(fields, "encoded"),
    )


@dataclass(frozen=True)
class Home:
    """The `environment_wall` of `PlaceAnswer`."""

    wall: Id
    agent: Id


def home_of(fields: Fields) -> Home:
    return Home(
        wall=id_of(fields, "wall"),
        agent=id_of(fields, "agent"),
    )


@dataclass(frozen=True)
class PlaceAnswer:
    """The answer of `GET /v1/keys/{key}/place`."""

    key: Id
    name: str | None
    """the key's name: its actor's name, left out for a key begun before keys carried metadata"""
    key_name: str
    """the key's technical name: sreg_key_test_ or sreg_key_prod_ and 24 letters"""
    reason: str | None
    """why the key was made; null for a key begun before keys carried metadata"""
    developer: Id | None
    """the developer who ordered the key; null for a key begun before keys carried metadata"""
    tag: str | None
    """the key's actor tag; null for a key begun before keys carried metadata"""
    role: str | None
    """the key's role; null for a key begun before keys carried metadata"""
    environment: Target
    """the key's environment: sandbox or production"""
    origin: Id
    product: Id | None
    """null from a front of an older contract, which does not name it"""
    project: Home
    environment_wall: Home | None


def place_answer_of(fields: Fields) -> PlaceAnswer:
    return PlaceAnswer(
        key=id_of(fields, "key"),
        name=None if fields.is_null("name") else fields.text("name"),
        key_name=fields.text("key_name"),
        reason=None if fields.is_null("reason") else fields.text("reason"),
        developer=id_of(fields, "developer") if fields.has("developer") else None,
        tag=None if fields.is_null("tag") else fields.text("tag"),
        role=None if fields.is_null("role") else fields.text("role"),
        environment=word_of(fields, "environment", ("sandbox", "production")),
        origin=id_of(fields, "origin"),
        product=id_of(fields, "product") if fields.has("product") else None,
        project=home_of(fields.object("project")),
        environment_wall=home_of(fields.object("environment_wall")) if fields.has("environment_wall") else None,
    )


@dataclass(frozen=True)
class IssuedKey:
    """The answer of `POST /v1/platform/products/{product}/keys`."""

    key: Id
    name: str
    """the key's name: the actor's name"""
    key_name: str
    """the key's technical name: sreg_key_test_ or sreg_key_prod_ and 24 letters"""
    reason: str
    """why the key was made"""
    developer: Id
    tag: str
    """the key's actor tag"""
    role: str
    """the key's role"""
    environment: Target
    """the key's environment: sandbox or production"""
    secret: SecretKey
    """the secret, shown in this answer and no other"""
    text: ShownOnce
    """the secret's text, to be taken once and saved: nothing here holds it after"""


def issued_key_of(fields: Fields) -> IssuedKey:
    return IssuedKey(
        key=id_of(fields, "key"),
        name=fields.text("name"),
        key_name=fields.text("key_name"),
        reason=fields.text("reason"),
        developer=id_of(fields, "developer"),
        tag=fields.text("tag"),
        role=fields.text("role"),
        environment=word_of(fields, "environment", ("sandbox", "production")),
        secret=secret_of(fields, "secret"),
        text=shown_once_of(fields, "secret"),
    )


@dataclass(frozen=True)
class ListedKey:
    """The answer of `POST /v1/platform/products/{product}/keys/{key}/end`."""

    key: Id
    name: str | None
    """the key's name: its actor's name, left out for a key begun before keys carried metadata"""
    key_name: str
    """the key's technical name: sreg_key_test_ or sreg_key_prod_ and 24 letters"""
    reason: str | None
    """why the key was made, left out for a key begun before keys carried metadata"""
    developer: Id | None
    """the developer who ordered the key, left out for a key begun before keys carried metadata"""
    tag: str | None
    """the key's actor tag, left out for a key begun before keys carried metadata"""
    role: str | None
    """the key's role, left out for a key begun before keys carried metadata"""
    environment: Target
    """the key's environment: sandbox or production"""
    began: int
    """microseconds since 1970 at which the key began"""
    ended: int | None
    """microseconds since 1970 at which the key ended, left out while it stands"""


def listed_key_of(fields: Fields) -> ListedKey:
    return ListedKey(
        key=id_of(fields, "key"),
        name=None if fields.is_null("name") else fields.text("name"),
        key_name=fields.text("key_name"),
        reason=None if fields.is_null("reason") else fields.text("reason"),
        developer=id_of(fields, "developer") if fields.has("developer") else None,
        tag=None if fields.is_null("tag") else fields.text("tag"),
        role=None if fields.is_null("role") else fields.text("role"),
        environment=word_of(fields, "environment", ("sandbox", "production")),
        began=fields.number("began"),
        ended=fields.number("ended") if fields.has("ended") else None,
    )


@dataclass(frozen=True)
class KeyList:
    """The answer of `GET /v1/platform/products/{product}/keys`."""

    product: Id
    keys: tuple[ListedKey, ...]


def key_list_of(fields: Fields) -> KeyList:
    return KeyList(
        product=id_of(fields, "product"),
        keys=tuple(listed_key_of(each) for each in fields.entries("keys")),
    )


@dataclass(frozen=True)
class ProductDeleted:
    """The answer of `POST /v1/platform/products/{product}/delete`, `POST /v1/platform/products/{product}/admin/delete`."""

    product: Id
    state: Literal["closed"]
    """the product's state: closed"""


def product_deleted_of(fields: Fields) -> ProductDeleted:
    return ProductDeleted(
        product=id_of(fields, "product"),
        state=word_of(fields, "state", ("closed",)),
    )


@dataclass(frozen=True)
class UsageMeter:
    """The `acts` of `Usage`."""

    measured_at: str
    """ISO 8601 UTC time of the read"""
    source: str
    """where the meter's counter comes from"""
    status: str
    """measured when the value is a measured counter, pending when its roll-up has not finished, unknown when no counter exists"""
    unit: str
    """the unit: bytes, seconds or count"""
    value: int | None
    """the measured number in the meter's unit; null when the meter is pending or unknown"""


def usage_meter_of(fields: Fields) -> UsageMeter:
    return UsageMeter(
        measured_at=fields.text("measuredAt"),
        source=fields.text("source"),
        status=fields.text("status"),
        unit=fields.text("unit"),
        value=None if fields.is_null("value") else fields.number("value"),
    )


@dataclass(frozen=True)
class UsageDay:
    """One of `days` of `Usage`."""

    acts: UsageMeter
    awake_seconds: UsageMeter
    client_errors: UsageMeter
    cpu_seconds: UsageMeter
    egress_bytes: UsageMeter
    end: str
    """ISO 8601 UTC time: the next UTC midnight, or the read's time for the period's last day"""
    head_store_bytes: UsageMeter
    inbound_bytes: UsageMeter
    paused_seconds: UsageMeter
    reads: UsageMeter
    requests: UsageMeter
    server_errors: UsageMeter
    start: str
    """ISO 8601 UTC time: the day's UTC midnight, or the period's start for its first day"""
    writes: UsageMeter


def usage_day_of(fields: Fields) -> UsageDay:
    return UsageDay(
        acts=usage_meter_of(fields.object("acts")),
        awake_seconds=usage_meter_of(fields.object("awakeSeconds")),
        client_errors=usage_meter_of(fields.object("clientErrors")),
        cpu_seconds=usage_meter_of(fields.object("cpuSeconds")),
        egress_bytes=usage_meter_of(fields.object("egressBytes")),
        end=fields.text("end"),
        head_store_bytes=usage_meter_of(fields.object("headStoreBytes")),
        inbound_bytes=usage_meter_of(fields.object("inboundBytes")),
        paused_seconds=usage_meter_of(fields.object("pausedSeconds")),
        reads=usage_meter_of(fields.object("reads")),
        requests=usage_meter_of(fields.object("requests")),
        server_errors=usage_meter_of(fields.object("serverErrors")),
        start=fields.text("start"),
        writes=usage_meter_of(fields.object("writes")),
    )


@dataclass(frozen=True)
class UsageTimeMeter:
    """The `lastPauseAt` of `Usage`."""

    measured_at: str
    """ISO 8601 UTC time of the read"""
    source: str
    """where the meter's counter comes from"""
    status: str
    """measured when the value is a measured time, pending when its roll-up has not finished, unknown when no counter exists"""
    unit: str
    """the unit: time"""
    value: str | None
    """ISO 8601 UTC time of the event; null when there is none"""


def usage_time_meter_of(fields: Fields) -> UsageTimeMeter:
    return UsageTimeMeter(
        measured_at=fields.text("measuredAt"),
        source=fields.text("source"),
        status=fields.text("status"),
        unit=fields.text("unit"),
        value=None if fields.is_null("value") else fields.text("value"),
    )


@dataclass(frozen=True)
class UsagePeriod:
    """The `period` of `Usage`."""

    end: str
    """ISO 8601 UTC time: the read's time"""
    start: str
    """ISO 8601 UTC time: the start of the current UTC calendar month"""


def usage_period_of(fields: Fields) -> UsagePeriod:
    return UsagePeriod(
        end=fields.text("end"),
        start=fields.text("start"),
    )


@dataclass(frozen=True)
class Usage:
    """The answer of `GET /v1/products/{product}/walls/{wall}/usage`."""

    acts: UsageMeter
    awake_seconds: UsageMeter
    client_errors: UsageMeter
    cpu_seconds: UsageMeter
    database_bytes: UsageMeter
    days: tuple[UsageDay, ...]
    egress_bytes: UsageMeter
    head_store_bytes: UsageMeter
    inbound_bytes: UsageMeter
    last_pause_at: UsageTimeMeter
    last_wake_at: UsageTimeMeter
    monthly_active_users: UsageMeter
    paused_seconds: UsageMeter
    period: UsagePeriod
    reads: UsageMeter
    requests: UsageMeter
    server_errors: UsageMeter
    writes: UsageMeter


def usage_of(fields: Fields) -> Usage:
    return Usage(
        acts=usage_meter_of(fields.object("acts")),
        awake_seconds=usage_meter_of(fields.object("awakeSeconds")),
        client_errors=usage_meter_of(fields.object("clientErrors")),
        cpu_seconds=usage_meter_of(fields.object("cpuSeconds")),
        database_bytes=usage_meter_of(fields.object("databaseBytes")),
        days=tuple(usage_day_of(each) for each in fields.entries("days")),
        egress_bytes=usage_meter_of(fields.object("egressBytes")),
        head_store_bytes=usage_meter_of(fields.object("headStoreBytes")),
        inbound_bytes=usage_meter_of(fields.object("inboundBytes")),
        last_pause_at=usage_time_meter_of(fields.object("lastPauseAt")),
        last_wake_at=usage_time_meter_of(fields.object("lastWakeAt")),
        monthly_active_users=usage_meter_of(fields.object("monthlyActiveUsers")),
        paused_seconds=usage_meter_of(fields.object("pausedSeconds")),
        period=usage_period_of(fields.object("period")),
        reads=usage_meter_of(fields.object("reads")),
        requests=usage_meter_of(fields.object("requests")),
        server_errors=usage_meter_of(fields.object("serverErrors")),
        writes=usage_meter_of(fields.object("writes")),
    )


@dataclass(frozen=True)
class KindUpdate:
    """One of `updates` of `ActRow`."""

    tag: Literal["declared", "moved", "data_step", "deprecated", "end_moved", "retired", "kept", "rollback"]
    """declared, moved, data_step (a move whose act brings units to the version), deprecated, end_moved, retired, kept (put back in force) or rollback"""
    kind: str
    """the name of the kind updated"""
    version: int | None
    """the version declared or moved to; left out for a step of a kind's end"""
    restores: int | None
    """the earlier version whose body a rollback's version restores; left out for any other update"""
    ends: int | None
    """microseconds, the end a moved end states, or when a retired kind retired; left out for any other update"""
    reason: str | None
    """why the update is made, as its act states it; null when the deploy that made it stated no reason"""


def kind_update_of(fields: Fields) -> KindUpdate:
    return KindUpdate(
        tag=word_of(fields, "tag", ("declared", "moved", "data_step", "deprecated", "end_moved", "retired", "kept", "rollback")),
        kind=fields.text("kind"),
        version=fields.number("version") if fields.has("version") else None,
        restores=fields.number("restores") if fields.has("restores") else None,
        ends=fields.number("ends") if fields.has("ends") else None,
        reason=None if fields.is_null("reason") else fields.text("reason"),
    )


@dataclass(frozen=True)
class ActRow:
    """One of `acts` of `ActsList`."""

    id: Id
    at: str
    """ISO 8601 UTC time of the act"""
    agent: Id
    outcome: Literal["accepted", "refused"]
    """accepted or refused"""
    code: str | None
    """the refusal code, null for an accepted act"""
    words: str
    """what the refusal says, empty for an accepted act"""
    next: str
    """the next step of the refusal, empty for an accepted act"""
    called: str | None
    """the name of the operation kind the act called; null when it called none or its stored command does not read back, which the act's outcome tells apart"""
    operation: str | None
    """the operation the act called, such as start, state, join or move; null when its content was not one operation"""
    operations: tuple[str, ...]
    """every unit operation the act called, in ascending order; empty when it called none"""
    updates: tuple[KindUpdate, ...] | None
    """null from a front of an older contract, which does not name it"""


def act_row_of(fields: Fields) -> ActRow:
    return ActRow(
        id=id_of(fields, "id"),
        at=fields.text("at"),
        agent=id_of(fields, "agent"),
        outcome=word_of(fields, "outcome", ("accepted", "refused")),
        code=None if fields.is_null("code") else fields.text("code"),
        words=fields.text("words"),
        next=fields.text("next"),
        called=None if fields.is_null("called") else fields.text("called"),
        operation=None if fields.is_null("operation") else fields.text("operation"),
        operations=tuple(fields.texts("operations")),
        updates=tuple(kind_update_of(each) for each in fields.entries("updates")) if fields.has("updates") else None,
    )


@dataclass(frozen=True)
class ActsList:
    """The answer of `GET /v1/products/{product}/walls/{wall}/acts`."""

    acts: tuple[ActRow, ...]
    next: str | None
    """the cursor to send as `after` for the next page, empty on the last page"""


def acts_list_of(fields: Fields) -> ActsList:
    return ActsList(
        acts=tuple(act_row_of(each) for each in fields.entries("acts")),
        next=cursor_of(fields, "next"),
    )


@dataclass(frozen=True)
class CodeCount:
    """One of `codes` of `ActCounts`."""

    acts: int
    """how many refused acts of the window hold the code"""
    code: str
    """the refusal code"""


def code_count_of(fields: Fields) -> CodeCount:
    return CodeCount(
        acts=fields.number("acts"),
        code=fields.text("code"),
    )


@dataclass(frozen=True)
class ActCounts:
    """The answer of `GET /v1/products/{product}/walls/{wall}/acts/count`."""

    accepted: int
    """how many acts of the window were accepted"""
    codes: tuple[CodeCount, ...]
    from_: str
    """ISO 8601 UTC second the window starts at, included"""
    refused: int
    """how many acts of the window were refused"""
    to: str
    """ISO 8601 UTC second the window ends at, included"""


def act_counts_of(fields: Fields) -> ActCounts:
    return ActCounts(
        accepted=fields.number("accepted"),
        codes=tuple(code_count_of(each) for each in fields.entries("codes")),
        from_=fields.text("from"),
        refused=fields.number("refused"),
        to=fields.text("to"),
    )


@dataclass(frozen=True)
class Delivery:
    """One of `deliveries` of `Webhook`."""

    at: str
    """ISO 8601 UTC time of the delivery"""
    outcome: Literal["delivered", "failed"]
    """delivered or failed"""
    http_status: int | None
    """the endpoint's HTTP status, null when none answered"""
    attempts: int
    """how many attempts this delivery took"""


def delivery_of(fields: Fields) -> Delivery:
    return Delivery(
        at=fields.text("at"),
        outcome=word_of(fields, "outcome", ("delivered", "failed")),
        http_status=None if fields.is_null("httpStatus") else fields.number("httpStatus"),
        attempts=fields.number("attempts"),
    )


@dataclass(frozen=True)
class Webhook:
    """The answer of `POST /v1/products/{product}/walls/{wall}/webhooks`, `POST /v1/products/{product}/walls/{wall}/webhooks/{endpoint}/enable`."""

    id: Id
    url: str
    """the endpoint address"""
    signing_key_id: Id
    deliveries: tuple[Delivery, ...]


def webhook_of(fields: Fields) -> Webhook:
    return Webhook(
        id=id_of(fields, "id"),
        url=fields.text("url"),
        signing_key_id=id_of(fields, "signingKeyId"),
        deliveries=tuple(delivery_of(each) for each in fields.entries("deliveries")),
    )


@dataclass(frozen=True)
class Webhooks:
    """The answer of `GET /v1/products/{product}/walls/{wall}/webhooks`."""

    webhooks: tuple[Webhook, ...]


def webhooks_of(fields: Fields) -> Webhooks:
    return Webhooks(
        webhooks=tuple(webhook_of(each) for each in fields.entries("webhooks")),
    )


@dataclass(frozen=True)
class ReadinessCheck:
    """One of `checks` of `ReadinessRun`."""

    number: int
    """the check's number, from 1 to 6"""
    outcome: Literal["passed", "failed"]
    """passed or failed"""
    words: str
    """what the check measured or why it is not measured"""


def readiness_check_of(fields: Fields) -> ReadinessCheck:
    return ReadinessCheck(
        number=fields.number("number"),
        outcome=word_of(fields, "outcome", ("passed", "failed")),
        words=fields.text("words"),
    )


@dataclass(frozen=True)
class ReadinessRun:
    """The answer of `POST /v1/products/{product}/walls/{wall}/readiness-runs`."""

    id: Id
    version: int
    """the kind version measured"""
    opened_at: str
    """ISO 8601 UTC time the run opened"""
    closed_at: str | None
    """ISO 8601 UTC time the run closed, null while open"""
    checks: tuple[ReadinessCheck, ...]


def readiness_run_of(fields: Fields) -> ReadinessRun:
    return ReadinessRun(
        id=id_of(fields, "id"),
        version=fields.number("version"),
        opened_at=fields.text("openedAt"),
        closed_at=None if fields.is_null("closedAt") else fields.text("closedAt"),
        checks=tuple(readiness_check_of(each) for each in fields.entries("checks")),
    )


@dataclass(frozen=True)
class ReadinessRuns:
    """The answer of `GET /v1/products/{product}/walls/{wall}/readiness-runs`."""

    runs: tuple[ReadinessRun, ...]


def readiness_runs_of(fields: Fields) -> ReadinessRuns:
    return ReadinessRuns(
        runs=tuple(readiness_run_of(each) for each in fields.entries("runs")),
    )


@dataclass(frozen=True)
class ExportTable:
    """One of `tables` of `ExportMade`."""

    kind: str
    """the kind's name"""
    table: str
    """the table that holds the kind's current rows"""
    history_table: str
    """the table that holds the kind's version history"""
    rows: int
    """how many current rows the kind holds"""


def export_table_of(fields: Fields) -> ExportTable:
    return ExportTable(
        kind=fields.text("kind"),
        table=fields.text("table"),
        history_table=fields.text("historyTable"),
        rows=fields.number("rows"),
    )


@dataclass(frozen=True)
class ExportMade:
    """The answer of `POST /v1/products/{product}/walls/{wall}/exports`."""

    id: Id
    made_at: str
    """ISO 8601 UTC time the export was made"""
    tables: tuple[ExportTable, ...]
    download: str
    """where the export file downloads from"""


def export_made_of(fields: Fields) -> ExportMade:
    return ExportMade(
        id=id_of(fields, "id"),
        made_at=fields.text("madeAt"),
        tables=tuple(export_table_of(each) for each in fields.entries("tables")),
        download=fields.text("download"),
    )


@dataclass(frozen=True)
class ExportTransaction:
    """One of `transactions` of `ExportHistory`."""

    command: bytes
    """the hash of the command the trigger's claim signs, 32 bytes"""
    id: Id
    leaf: bytes
    """the transaction's leaf, 32 bytes"""
    sequence: int
    """the number of the block that seals the transaction"""
    trigger: Id


def export_transaction_of(fields: Fields) -> ExportTransaction:
    return ExportTransaction(
        command=sized_of(fields, "command", HASH_BYTES),
        id=id_of(fields, "id"),
        leaf=sized_of(fields, "leaf", HASH_BYTES),
        sequence=fields.number("sequence"),
        trigger=id_of(fields, "trigger"),
    )


@dataclass(frozen=True)
class ExportHistory:
    """The `history` of `ExportDump`."""

    blocks: tuple[SealedBlock, ...]
    heads: tuple[SignedHead, ...]
    transactions: tuple[ExportTransaction, ...]


def export_history_of(fields: Fields) -> ExportHistory:
    return ExportHistory(
        blocks=tuple(sealed_block_of(each) for each in fields.entries("blocks")),
        heads=tuple(signed_head_of(each) for each in fields.entries("heads")),
        transactions=tuple(export_transaction_of(each) for each in fields.entries("transactions")),
    )


@dataclass(frozen=True)
class ExportDump:
    """The answer of `GET /v1/products/{product}/walls/{wall}/exports/{through}`."""

    format: int
    """the dump's format version, 1 or 2, as the query asked"""
    history: ExportHistory | None
    statements: tuple[str, ...]
    """one Postgres statement, without its closing semicolon; the dump file is each followed by a semicolon and a newline, in order"""
    through: int
    """the act of the wall's sequence the dump is read through: every applied act at or before it, none after"""
    wall: Id


def export_dump_of(fields: Fields) -> ExportDump:
    return ExportDump(
        format=fields.number("format"),
        history=export_history_of(fields.object("history")) if fields.has("history") else None,
        statements=tuple(fields.texts("statements")),
        through=fields.number("through"),
        wall=id_of(fields, "wall"),
    )


@dataclass(frozen=True)
class Verified:
    """The answer of `POST /v1/products/{product}/walls/{wall}/verify`."""

    kind: Literal["record", "act"]
    """record or act"""
    id: Id
    head_sealed_at: str
    """ISO 8601 UTC time of the act the head sealed"""
    head_root: bytes
    """the signed head's 32 bytes"""
    holds: bool
    """true when the wall's seal holds and the subject is under the head"""
    words: str
    """what the check found"""


def verified_of(fields: Fields) -> Verified:
    return Verified(
        kind=word_of(fields, "kind", ("record", "act")),
        id=id_of(fields, "id"),
        head_sealed_at=fields.text("headSealedAt"),
        head_root=sized_of(fields, "headRoot", HASH_BYTES),
        holds=fields.boolean("holds"),
        words=fields.text("words"),
    )


@dataclass(frozen=True)
class DeployedKind:
    """The `carried` of `DeployRow`."""

    act: str
    """declare_kind or move"""
    kind: str
    """the kind the act declares or moves to"""
    version: int
    """the version of the kind the act declares or moves to"""


def deployed_kind_of(fields: Fields) -> DeployedKind:
    return DeployedKind(
        act=fields.text("act"),
        kind=fields.text("kind"),
        version=fields.number("version"),
    )


@dataclass(frozen=True)
class DeployRow:
    """One of `deploys` of `DeployList`."""

    agent: Id
    at: str
    """ISO 8601 UTC time of the act"""
    carried: DeployedKind | None
    code: str | None
    """the refusal's code, null for an applied act"""
    key: Id | None
    """the key that signed the act; left out for an act a kind of the wall caused, which no key signs"""
    next: str | None
    """the refusal's next step; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    outcome: str
    """applied or refused"""
    says: str | None
    """what the refusal says; null for an applied act and for a code whose unit writes no words; null from a front of an older contract, which does not name it"""
    transaction: Id
    updates: tuple[KindUpdate, ...] | None
    """null from a front of an older contract, which does not name it"""


def deploy_row_of(fields: Fields) -> DeployRow:
    return DeployRow(
        agent=id_of(fields, "agent"),
        at=fields.text("at"),
        carried=deployed_kind_of(fields.object("carried")) if fields.has("carried") else None,
        code=None if fields.is_null("code") else fields.text("code"),
        key=id_of(fields, "key") if fields.has("key") else None,
        next=None if not fields.has("next") or fields.is_null("next") else fields.text("next"),
        outcome=fields.text("outcome"),
        says=None if not fields.has("says") or fields.is_null("says") else fields.text("says"),
        transaction=id_of(fields, "transaction"),
        updates=tuple(kind_update_of(each) for each in fields.entries("updates")) if fields.has("updates") else None,
    )


@dataclass(frozen=True)
class RetiredKind:
    """One of `retired` of `DeployList`."""

    transaction: Id
    update: KindUpdate


def retired_kind_of(fields: Fields) -> RetiredKind:
    return RetiredKind(
        transaction=id_of(fields, "transaction"),
        update=kind_update_of(fields.object("update")),
    )


@dataclass(frozen=True)
class DeployList:
    """The answer of `GET /v1/products/{product}/walls/{wall}/deploys`."""

    wall: Id
    deploys: tuple[DeployRow, ...]
    retired: tuple[RetiredKind, ...] | None
    """null from a front of an older contract, which does not name it"""


def deploy_list_of(fields: Fields) -> DeployList:
    return DeployList(
        wall=id_of(fields, "wall"),
        deploys=tuple(deploy_row_of(each) for each in fields.entries("deploys")),
        retired=tuple(retired_kind_of(each) for each in fields.entries("retired")) if fields.has("retired") else None,
    )


@dataclass(frozen=True)
class ClientRequests:
    """One of `clients` of `WallTelemetry`."""

    name: str | None
    """the header's text, at most 128 characters; null when it was not sent as text"""
    requests: int
    """requests of the client"""
    sent: str
    """what the request's user-agent header held: named, none or not text"""


def client_requests_of(fields: Fields) -> ClientRequests:
    return ClientRequests(
        name=None if fields.is_null("name") else fields.text("name"),
        requests=fields.number("requests"),
        sent=fields.text("sent"),
    )


@dataclass(frozen=True)
class KeyRequests:
    """One of `keys` of `WallTelemetry`."""

    agent: Id
    key: Id
    limit: int | None
    """requests a second the key's environment allows; null when it states no limit"""
    over_limit: int
    """requests of the key refused because it had made its limit in the second"""
    peak: int
    """the most requests of the key in one second"""
    proven: int
    """proofs of the key that held"""
    within: int
    """requests of the key within its limit, every one when its environment states no limit"""


def key_requests_of(fields: Fields) -> KeyRequests:
    return KeyRequests(
        agent=id_of(fields, "agent"),
        key=id_of(fields, "key"),
        limit=None if fields.is_null("limit") else fields.number("limit"),
        over_limit=fields.number("overLimit"),
        peak=fields.number("peak"),
        proven=fields.number("proven"),
        within=fields.number("within"),
    )


@dataclass(frozen=True)
class RefusedProofs:
    """One of `refusedProofs` of `WallTelemetry`."""

    code: str
    """the refusal's code"""
    refused: int
    """proofs refused with the code"""


def refused_proofs_of(fields: Fields) -> RefusedProofs:
    return RefusedProofs(
        code=fields.text("code"),
        refused=fields.number("refused"),
    )


@dataclass(frozen=True)
class RequestRow:
    """One of `requests` of `WallTelemetry`."""

    agent: str | None
    """the agent the request's proof proved; null when no proof held"""
    at: int
    """when the request was answered, in microseconds: for a request a proof proved, the database's time its line was kept in the wall's request log; for one no proof proved, the front's"""
    client: str | None
    """the user-agent header's text, at most 128 characters; null when it was not sent as text"""
    id: Id
    key: str | None
    """the key the request's proof proved with; null when no proof held"""
    method: str
    """the request's method, at most 16 characters"""
    route: str | None
    """the route's method and path as the contract lists them; null for a request no route has"""
    sent: str
    """what the request's user-agent header held: named, none or not text"""
    status: int
    """the reply's HTTP status"""
    took: int
    """the time the front took to answer, in microseconds, from the request read whole to its reply"""


def request_row_of(fields: Fields) -> RequestRow:
    return RequestRow(
        agent=None if fields.is_null("agent") else fields.text("agent"),
        at=fields.number("at"),
        client=None if fields.is_null("client") else fields.text("client"),
        id=id_of(fields, "id"),
        key=None if fields.is_null("key") else fields.text("key"),
        method=fields.text("method"),
        route=None if fields.is_null("route") else fields.text("route"),
        sent=fields.text("sent"),
        status=fields.number("status"),
        took=fields.number("took"),
    )


@dataclass(frozen=True)
class StatusClassRequests:
    """One of `classes` of `RouteRequests`."""

    class_: str
    """the status class: 1xx, 2xx, 3xx, 4xx or 5xx"""
    requests: int
    """requests answered with a status of the class"""


def status_class_requests_of(fields: Fields) -> StatusClassRequests:
    return StatusClassRequests(
        class_=fields.text("class"),
        requests=fields.number("requests"),
    )


@dataclass(frozen=True)
class RouteRequests:
    """One of `routes` of `WallTelemetry`."""

    classes: tuple[StatusClassRequests, ...]
    over_limit: int
    """requests refused because their key had made its limit in the second"""
    p50: int | None
    """the median time the front took, in microseconds; null for no request"""
    p95: int | None
    """the 95th percentile of the time the front took, in microseconds; null for no request"""
    p99: int | None
    """the 99th percentile of the time the front took, in microseconds; null for no request"""
    requests: int
    """requests answered since the front started"""
    route: str | None
    """the route's method and path as the contract lists them; null for requests no route has or a gate timeout whose request head named no route"""
    timeouts: int
    """requests whose body did not come within the front's read deadline, refused JG1599, and connections the product's gate ended at a deadline; a gate timeout is counted under the route its request head named, or under no route when it named none"""
    window: int
    """the latest requests the percentiles are taken over, at most 1024"""


def route_requests_of(fields: Fields) -> RouteRequests:
    return RouteRequests(
        classes=tuple(status_class_requests_of(each) for each in fields.entries("classes")),
        over_limit=fields.number("overLimit"),
        p50=None if fields.is_null("p50") else fields.number("p50"),
        p95=None if fields.is_null("p95") else fields.number("p95"),
        p99=None if fields.is_null("p99") else fields.number("p99"),
        requests=fields.number("requests"),
        route=None if fields.is_null("route") else fields.text("route"),
        timeouts=fields.number("timeouts"),
        window=fields.number("window"),
    )


@dataclass(frozen=True)
class WallTelemetry:
    """One of `walls` of `Telemetry`."""

    clients: tuple[ClientRequests, ...]
    clients_beyond: int
    """requests of clients past the 64 names counted apart"""
    keys: tuple[KeyRequests, ...]
    refused_proofs: tuple[RefusedProofs, ...]
    requests: tuple[RequestRow, ...]
    routes: tuple[RouteRequests, ...]
    wall: str | None
    """the wall the requests' proofs proved, or the wall a timed-out request's path names when the front holds it; null for the other requests no proof proved"""


def wall_telemetry_of(fields: Fields) -> WallTelemetry:
    return WallTelemetry(
        clients=tuple(client_requests_of(each) for each in fields.entries("clients")),
        clients_beyond=fields.number("clientsBeyond"),
        keys=tuple(key_requests_of(each) for each in fields.entries("keys")),
        refused_proofs=tuple(refused_proofs_of(each) for each in fields.entries("refusedProofs")),
        requests=tuple(request_row_of(each) for each in fields.entries("requests")),
        routes=tuple(route_requests_of(each) for each in fields.entries("routes")),
        wall=None if fields.is_null("wall") else fields.text("wall"),
    )


@dataclass(frozen=True)
class Telemetry:
    """The answer of `GET /v1/products/{product}/walls/{wall}/telemetry`, `GET /v1/platform/telemetry`."""

    contract: int
    """the contract version the front answers"""
    since: int
    """the front's time when it started counting, in microseconds: a front started again starts its counts empty and reads each wall's requests back from the database"""
    walls: tuple[WallTelemetry, ...]


def telemetry_of(fields: Fields) -> Telemetry:
    return Telemetry(
        contract=fields.number("contract"),
        since=fields.number("since"),
        walls=tuple(wall_telemetry_of(each) for each in fields.entries("walls")),
    )


@dataclass(frozen=True)
class DeveloperInvited:
    """The answer of `POST /v1/platform/organizations/{organization}/developers`."""

    developer: Id
    organization: Id
    membership: Id


def developer_invited_of(fields: Fields) -> DeveloperInvited:
    return DeveloperInvited(
        developer=id_of(fields, "developer"),
        organization=id_of(fields, "organization"),
        membership=id_of(fields, "membership"),
    )


@dataclass(frozen=True)
class ProductRenamed:
    """The answer of `POST /v1/platform/products/{product}/rename`."""

    product: Id
    name: str
    """the product's name"""


def product_renamed_of(fields: Fields) -> ProductRenamed:
    return ProductRenamed(
        product=id_of(fields, "product"),
        name=fields.text("name"),
    )


@dataclass(frozen=True)
class ProductStopped:
    """The answer of `POST /v1/platform/products/{product}/stop`, `POST /v1/platform/products/{product}/admin/stop`."""

    product: Id
    state: str
    """the product's state: stopped"""


def product_stopped_of(fields: Fields) -> ProductStopped:
    return ProductStopped(
        product=id_of(fields, "product"),
        state=fields.text("state"),
    )


@dataclass(frozen=True)
class ProductRestored:
    """The answer of `POST /v1/platform/products/{product}/restore`, `POST /v1/platform/products/{product}/admin/restore`."""

    product: Id
    state: str
    """the product's state: active"""
    keys: tuple[IssuedKey, ...]


def product_restored_of(fields: Fields) -> ProductRestored:
    return ProductRestored(
        product=id_of(fields, "product"),
        state=fields.text("state"),
        keys=tuple(issued_key_of(each) for each in fields.entries("keys")),
    )


@dataclass(frozen=True)
class ProductRolledBack:
    """The answer of `POST /v1/platform/products/{product}/admin/rollback`."""

    product: Id
    moved: int
    """how many kind moves were applied"""


def product_rolled_back_of(fields: Fields) -> ProductRolledBack:
    return ProductRolledBack(
        product=id_of(fields, "product"),
        moved=fields.number("moved"),
    )


@dataclass(frozen=True)
class MemberRemoved:
    """The answer of `POST /v1/platform/products/{product}/members/{member}/remove`."""

    product: Id
    developer: Id
    state: str
    """the member's state on the product: removed"""


def member_removed_of(fields: Fields) -> MemberRemoved:
    return MemberRemoved(
        product=id_of(fields, "product"),
        developer=id_of(fields, "developer"),
        state=fields.text("state"),
    )


@dataclass(frozen=True)
class AgentGrant:
    """One of `grants` of `AgentKeyList`."""

    held: bool
    """true while the agent is a member of the node; false once the grant was taken back"""
    node: Id
    operation: int
    """the number of the operation the node grants: 1 start, 2 state, 3 retract, 4 join, 5 leave, 6 move, 7 declare, 8 end, 9 found, 10 begin key, 11 end key, 12 grant, 13 read, 14 erase"""


def agent_grant_of(fields: Fields) -> AgentGrant:
    return AgentGrant(
        held=fields.boolean("held"),
        node=id_of(fields, "node"),
        operation=fields.number("operation"),
    )


@dataclass(frozen=True)
class AgentKeyRow:
    """One of `keys` of `AgentKeyList`."""

    began: int
    """microseconds since 1970 at which the key began"""
    developer: Id | None
    """the developer who ordered the key; null for a key begun before keys carried metadata"""
    ended: int | None
    """microseconds since 1970 at which the key ended, left out while it stands"""
    key: Id
    name: str | None
    """the key's actor name; null for a key begun before keys carried metadata"""
    reason: str | None
    """why the key was made; null for a key begun before keys carried metadata"""
    role: str | None
    """the key's role; null for a key begun before keys carried metadata"""
    tag: str | None
    """the key's actor tag; null for a key begun before keys carried metadata"""


def agent_key_row_of(fields: Fields) -> AgentKeyRow:
    return AgentKeyRow(
        began=fields.number("began"),
        developer=id_of(fields, "developer") if fields.has("developer") else None,
        ended=fields.number("ended") if fields.has("ended") else None,
        key=id_of(fields, "key"),
        name=None if fields.is_null("name") else fields.text("name"),
        reason=None if fields.is_null("reason") else fields.text("reason"),
        role=None if fields.is_null("role") else fields.text("role"),
        tag=None if fields.is_null("tag") else fields.text("tag"),
    )


@dataclass(frozen=True)
class AgentKeyList:
    """The answer of `GET /v1/products/{product}/walls/{wall}/agents/{agent}/keys`."""

    agent: Id
    grants: tuple[AgentGrant, ...]
    keys: tuple[AgentKeyRow, ...]


def agent_key_list_of(fields: Fields) -> AgentKeyList:
    return AgentKeyList(
        agent=id_of(fields, "agent"),
        grants=tuple(agent_grant_of(each) for each in fields.entries("grants")),
        keys=tuple(agent_key_row_of(each) for each in fields.entries("keys")),
    )


@dataclass(frozen=True)
class UnitNode:
    """One of `nodes` of `UnitNodes`."""

    joined: bool
    """true when the unit is a member of the node now, its last row a join"""
    kind: str
    """the name of the kind the node is realized under"""
    node: Id
    sequence: int
    """the row's place among the rows of the node and the unit, from 1"""
    time: int
    """microseconds, the time of that row's transaction"""
    transaction: Id
    version: int
    """the version of that kind"""


def unit_node_of(fields: Fields) -> UnitNode:
    return UnitNode(
        joined=fields.boolean("joined"),
        kind=fields.text("kind"),
        node=id_of(fields, "node"),
        sequence=fields.number("sequence"),
        time=fields.number("time"),
        transaction=id_of(fields, "transaction"),
        version=fields.number("version"),
    )


@dataclass(frozen=True)
class UnitNodes:
    """The answer of `GET /v1/products/{product}/walls/{wall}/units/{unit}/nodes`."""

    unit: Id
    nodes: tuple[UnitNode, ...]
    next: str | None
    """the node to send as `after` for the next page, empty on the last page"""


def unit_nodes_of(fields: Fields) -> UnitNodes:
    return UnitNodes(
        unit=id_of(fields, "unit"),
        nodes=tuple(unit_node_of(each) for each in fields.entries("nodes")),
        next=cursor_of(fields, "next"),
    )


@dataclass(frozen=True)
class GrantList:
    """The answer of `GET /v1/products/{product}/walls/{wall}/grants`."""

    wall: Id
    grants: tuple[HeldGrant, ...]
    next: str | None
    """the grant to send as `after` for the next page, empty on the last page"""


def grant_list_of(fields: Fields) -> GrantList:
    return GrantList(
        wall=id_of(fields, "wall"),
        grants=tuple(held_grant_of(each) for each in fields.entries("grants")),
        next=cursor_of(fields, "next"),
    )


@dataclass(frozen=True)
class KindDependence:
    """One of `dependsOn` of `KindVersion`."""

    by: tuple[str, ...]
    """how it is named: link (the unit a link joins), link_node (the node that joins them), member (a kind its members may be), rule (a rule over its members reads that kind alone), parameter (a unit parameter's kind), start or join (a step makes one), follows (a trigger follows its units) or calls (a trigger calls it)"""
    kind: str
    """the name of the kind named"""


def kind_dependence_of(fields: Fields) -> KindDependence:
    return KindDependence(
        by=tuple(fields.texts("by")),
        kind=fields.text("kind"),
    )


@dataclass(frozen=True)
class KindVersion:
    """One of `versions` of `KindVersions`."""

    declared: HeldKind
    depends_on: tuple[KindDependence, ...]
    update: KindUpdate | None
    """null from a front of an older contract, which does not name it"""


def kind_version_of(fields: Fields) -> KindVersion:
    return KindVersion(
        declared=held_kind_of(fields.object("declared")),
        depends_on=tuple(kind_dependence_of(each) for each in fields.entries("dependsOn")),
        update=kind_update_of(fields.object("update")) if fields.has("update") else None,
    )


@dataclass(frozen=True)
class KindVersions:
    """The answer of `GET /v1/products/{product}/walls/{wall}/kinds/{kind}/versions`."""

    wall: Id
    kind: str
    """the kind's name"""
    versions: tuple[KindVersion, ...]
    dependents: tuple[str, ...]
    """the name of a kind in force on the wall that names this kind"""
    next: str | None
    """the version to send as `after` for the next page, empty on the last page"""


def kind_versions_of(fields: Fields) -> KindVersions:
    return KindVersions(
        wall=id_of(fields, "wall"),
        kind=fields.text("kind"),
        versions=tuple(kind_version_of(each) for each in fields.entries("versions")),
        dependents=tuple(fields.texts("dependents")),
        next=cursor_of(fields, "next"),
    )


@dataclass(frozen=True)
class AgentOperations:
    """One of `agents` of `EnvironmentOperations`."""

    accepted: int
    """how many of the agent's acts were accepted"""
    agent: Id
    refused: int
    """how many of the agent's acts were refused"""


def agent_operations_of(fields: Fields) -> AgentOperations:
    return AgentOperations(
        accepted=fields.number("accepted"),
        agent=id_of(fields, "agent"),
        refused=fields.number("refused"),
    )


@dataclass(frozen=True)
class EnvironmentOperations:
    """One of `environments` of `PlatformOperations`."""

    accepted: int
    """how many acts were accepted; 0 for a wall that was not read"""
    agents: tuple[AgentOperations, ...]
    agents_beyond: int
    """how many more agents acted than the 100 listed, which are those with the most acts; their acts are in the totals"""
    codes: tuple[CodeCount, ...]
    environment: str
    """project (the product's definitions), live or sandbox"""
    product: Id
    refused: int
    """how many acts were refused; 0 for a wall that was not read"""
    unread: str | None
    """the code the wall's open was refused with, so its acts are in no total; null for a wall that was read"""
    wall: Id


def environment_operations_of(fields: Fields) -> EnvironmentOperations:
    return EnvironmentOperations(
        accepted=fields.number("accepted"),
        agents=tuple(agent_operations_of(each) for each in fields.entries("agents")),
        agents_beyond=fields.number("agentsBeyond"),
        codes=tuple(code_count_of(each) for each in fields.entries("codes")),
        environment=fields.text("environment"),
        product=id_of(fields, "product"),
        refused=fields.number("refused"),
        unread=None if fields.is_null("unread") else fields.text("unread"),
        wall=id_of(fields, "wall"),
    )


@dataclass(frozen=True)
class ProductOperations:
    """One of `products` of `PlatformOperations`."""

    accepted: int
    """how many acts were accepted"""
    product: Id
    refused: int
    """how many acts were refused"""


def product_operations_of(fields: Fields) -> ProductOperations:
    return ProductOperations(
        accepted=fields.number("accepted"),
        product=id_of(fields, "product"),
        refused=fields.number("refused"),
    )


@dataclass(frozen=True)
class PlatformOperations:
    """The answer of `GET /v1/platform/operations`."""

    accepted: int
    """how many acts were accepted"""
    codes: tuple[CodeCount, ...]
    environments: tuple[EnvironmentOperations, ...]
    from_: str
    """ISO 8601 UTC second the window starts at, included"""
    next: str | None
    """the wall to send as `after` for the next page, with the same from and to, empty on the last page"""
    products: tuple[ProductOperations, ...]
    refused: int
    """how many acts were refused"""
    to: str
    """ISO 8601 UTC second the window ends at, included"""
    total: int
    """how many acts were made: accepted and refused together"""


def platform_operations_of(fields: Fields) -> PlatformOperations:
    return PlatformOperations(
        accepted=fields.number("accepted"),
        codes=tuple(code_count_of(each) for each in fields.entries("codes")),
        environments=tuple(environment_operations_of(each) for each in fields.entries("environments")),
        from_=fields.text("from"),
        next=cursor_of(fields, "next"),
        products=tuple(product_operations_of(each) for each in fields.entries("products")),
        refused=fields.number("refused"),
        to=fields.text("to"),
        total=fields.number("total"),
    )


@dataclass(frozen=True)
class TokenIssuer:
    """One of `issuers` of `TokenKeySettings`."""

    audience: str
    """the client id the issuer's ID tokens must name in aud"""
    discovery: str
    """the https address of the issuer's OpenID Connect discovery document"""
    issuer: str
    """the issuer's iss, exactly as its ID tokens name it"""


def token_issuer_of(fields: Fields) -> TokenIssuer:
    return TokenIssuer(
        audience=fields.text("audience"),
        discovery=fields.text("discovery"),
        issuer=fields.text("issuer"),
    )


@dataclass(frozen=True)
class TokenKeySettings:
    """The `settings` of `TokenKey`."""

    issuer_fact: Id
    issuers: tuple[TokenIssuer, ...]
    kind: str
    """the name of the agent kind in force on the wall that a user is started under"""
    more_roles: tuple[Id, ...]
    """another grant node of the wall a user who signs in for the first time joins"""
    origins: tuple[str, ...]
    """an origin a sign-in may come from: scheme, host and port, as a browser sends Origin"""
    role: Id
    subject_fact: Id
    token_fact: Id | None
    """the sensitive fact of the kind that keeps the ID token of each device's sign-in"""


def token_key_settings_of(fields: Fields) -> TokenKeySettings:
    return TokenKeySettings(
        issuer_fact=id_of(fields, "issuerFact"),
        issuers=tuple(token_issuer_of(each) for each in fields.entries("issuers")),
        kind=fields.text("kind"),
        more_roles=ids_of(fields, "moreRoles"),
        origins=tuple(fields.texts("origins")),
        role=id_of(fields, "role"),
        subject_fact=id_of(fields, "subjectFact"),
        token_fact=id_of(fields, "tokenFact") if fields.has("tokenFact") else None,
    )


@dataclass(frozen=True)
class TokenKey:
    """The answer of `POST /v1/products/{product}/walls/{wall}/token-keys`, `POST /v1/products/{product}/walls/{wall}/token-keys/{publishable}/settings`."""

    agent: Id
    key: Id
    origin: Id
    public: bytes
    """the 32 public bytes of the front's Ed25519 key for this token key"""
    publishable: Id
    settings: TokenKeySettings
    standing: bool
    """true while the front's key is begun on the wall and not ended, so users can sign in"""


def token_key_of(fields: Fields) -> TokenKey:
    return TokenKey(
        agent=id_of(fields, "agent"),
        key=id_of(fields, "key"),
        origin=id_of(fields, "origin"),
        public=sized_of(fields, "public", KEY_BYTES),
        publishable=id_of(fields, "publishable"),
        settings=token_key_settings_of(fields.object("settings")),
        standing=fields.boolean("standing"),
    )


@dataclass(frozen=True)
class TokenKeys:
    """The answer of `GET /v1/products/{product}/walls/{wall}/token-keys`."""

    wall: Id
    keys: tuple[TokenKey, ...]


def token_keys_of(fields: Fields) -> TokenKeys:
    return TokenKeys(
        wall=id_of(fields, "wall"),
        keys=tuple(token_key_of(each) for each in fields.entries("keys")),
    )


@dataclass(frozen=True)
class StatementLine:
    """One of `lines` of `Statement`."""

    amount: int
    """the line's amount in minor units, signed"""
    balance: int
    """the holding's balance after the line, in minor units"""
    line: int
    """the line's place in its transaction, from 1"""
    time: int
    """microseconds, the time of the act"""
    transaction: Id


def statement_line_of(fields: Fields) -> StatementLine:
    return StatementLine(
        amount=fields.number("amount"),
        balance=fields.number("balance"),
        line=fields.number("line"),
        time=fields.number("time"),
        transaction=id_of(fields, "transaction"),
    )


@dataclass(frozen=True)
class Statement:
    """The answer of `GET /v1/products/{product}/walls/{wall}/units/{unit}/statement`."""

    from_: str
    """ISO 8601 UTC time the period starts, held"""
    lines: tuple[StatementLine, ...]
    measure: Id
    to: str
    """ISO 8601 UTC time the period ends, held"""
    unit: Id


def statement_of(fields: Fields) -> Statement:
    return Statement(
        from_=fields.text("from"),
        lines=tuple(statement_line_of(each) for each in fields.entries("lines")),
        measure=id_of(fields, "measure"),
        to=fields.text("to"),
        unit=id_of(fields, "unit"),
    )


@dataclass(frozen=True)
class UnitAtFact:
    """One of `facts` of `UnitAt`."""

    attribute: Id
    name: str | None
    """the fact's name as the declaring act stated it; null when none was stated"""
    value: bytes
    """the value as the unit encodes it; a sensitive value is the sealed bytes its row holds"""
    value_type: int
    """the number of the value's type"""


def unit_at_fact_of(fields: Fields) -> UnitAtFact:
    return UnitAtFact(
        attribute=id_of(fields, "attribute"),
        name=None if fields.is_null("name") else fields.text("name"),
        value=bytes_of(fields, "value"),
        value_type=fields.number("valueType"),
    )


@dataclass(frozen=True)
class NetHolding:
    """One of `holdings` of `UnitAt`."""

    measure: Id
    net: int
    """the sum of the holding's lines, in minor units"""


def net_holding_of(fields: Fields) -> NetHolding:
    return NetHolding(
        measure=id_of(fields, "measure"),
        net=fields.number("net"),
    )


@dataclass(frozen=True)
class UnitAt:
    """The answer of `GET /v1/products/{product}/walls/{wall}/units/{unit}/as-of`."""

    at: str
    """ISO 8601 UTC time asked"""
    facts: tuple[UnitAtFact, ...]
    holdings: tuple[NetHolding, ...]
    stood: bool
    """true when a version of the unit was made at or before the time"""
    transaction: str | None
    """the transaction that made that version; null when none"""
    unit: Id
    version: int | None
    """the last version made at or before the time; null when none"""


def unit_at_of(fields: Fields) -> UnitAt:
    return UnitAt(
        at=fields.text("at"),
        facts=tuple(unit_at_fact_of(each) for each in fields.entries("facts")),
        holdings=tuple(net_holding_of(each) for each in fields.entries("holdings")),
        stood=fields.boolean("stood"),
        transaction=None if fields.is_null("transaction") else fields.text("transaction"),
        unit=id_of(fields, "unit"),
        version=None if fields.is_null("version") else fields.number("version"),
    )


@dataclass(frozen=True)
class UnitDated:
    """The answer of `GET /v1/products/{product}/walls/{wall}/units/{unit}/dated`."""

    business_date: int | None
    """microseconds, the business date the version states; null when none"""
    date: str
    """ISO 8601 UTC time asked"""
    facts: tuple[UnitAtFact, ...]
    head: SignedHead | None
    holdings: tuple[NetHolding, ...]
    proof: LeafProof | None
    sealing: SignedHead | None
    stood: bool
    """true when a version stood dated by then"""
    transaction: str | None
    """the transaction that made that version; null when none"""
    unit: Id
    version: int | None
    """the version in force at the date; null when none"""


def unit_dated_of(fields: Fields) -> UnitDated:
    return UnitDated(
        business_date=None if fields.is_null("businessDate") else fields.number("businessDate"),
        date=fields.text("date"),
        facts=tuple(unit_at_fact_of(each) for each in fields.entries("facts")),
        head=signed_head_of(fields.object("head")) if fields.has("head") else None,
        holdings=tuple(net_holding_of(each) for each in fields.entries("holdings")),
        proof=leaf_proof_of(fields.object("proof")) if fields.has("proof") else None,
        sealing=signed_head_of(fields.object("sealing")) if fields.has("sealing") else None,
        stood=fields.boolean("stood"),
        transaction=None if fields.is_null("transaction") else fields.text("transaction"),
        unit=id_of(fields, "unit"),
        version=None if fields.is_null("version") else fields.number("version"),
    )


@dataclass(frozen=True)
class SignInAnswer:
    """The answer of `POST /v1/products/{product}/walls/{wall}/sign-in`."""

    wall: Id
    agent: Id
    origin: Id
    key: Id


def sign_in_answer_of(fields: Fields) -> SignInAnswer:
    return SignInAnswer(
        wall=id_of(fields, "wall"),
        agent=id_of(fields, "agent"),
        origin=id_of(fields, "origin"),
        key=id_of(fields, "key"),
    )


@dataclass(frozen=True)
class EffectAnswerBody:
    """The answer of `POST /v1/products/{product}/walls/{wall}/effects/reserve`, `POST /v1/products/{product}/walls/{wall}/effects/confirm`, `POST /v1/products/{product}/walls/{wall}/effects/release`, `POST /v1/products/{product}/walls/{wall}/effects/reconcile`."""

    key: str
    """the stable operation key text"""
    state: Literal["reserved", "applied", "unknown", "reconciled", "declined"] | None
    """the effect state: reserved, applied, unknown, reconciled or declined; null before a reserve"""
    permit: Id | None
    """the single-use applied permit issued by confirm, when one was issued"""
    permit_consumed: bool
    """true when the applied permit was consumed"""
    outbox_state: Literal["pending", "claimed", "delivered", "unknown", "reconciled", "declined"] | None
    """the outbox state: pending, claimed, delivered, unknown, reconciled or declined; null before an enqueue"""
    outbox_owner: Id | None
    """the agent that holds the outbox claim, when one stands"""
    outbox_claimed_until: int | None
    """microseconds, when the outbox claim ends, when one stands"""
    at: int
    """microseconds, the writer's time of the act"""


def effect_answer_body_of(fields: Fields) -> EffectAnswerBody:
    return EffectAnswerBody(
        key=fields.text("key"),
        state=None if fields.is_null("state") else cast(Literal["reserved", "applied", "unknown", "reconciled", "declined"], word_of(fields, "state", ("reserved", "applied", "unknown", "reconciled", "declined"))),
        permit=id_of(fields, "permit") if fields.has("permit") else None,
        permit_consumed=fields.boolean("permitConsumed"),
        outbox_state=None if fields.is_null("outboxState") else cast(Literal["pending", "claimed", "delivered", "unknown", "reconciled", "declined"], word_of(fields, "outboxState", ("pending", "claimed", "delivered", "unknown", "reconciled", "declined"))),
        outbox_owner=id_of(fields, "outboxOwner") if fields.has("outboxOwner") else None,
        outbox_claimed_until=fields.number("outboxClaimedUntil") if fields.has("outboxClaimedUntil") else None,
        at=fields.number("at"),
    )
