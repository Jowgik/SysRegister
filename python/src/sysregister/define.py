"""Definitions written in the developer's language (ADR 0005 section 5; founder, 2026-11-25: "JSON wire, SDKs generated from the contract, typed app
clients generated from each developer's kinds"; 2026-11-27: "a developer develops app using his language ... defines the tables and link with BE.
need change in tables? one migration. done.").

A kind is a class. Its fields are its facts: the annotation is the type of the value, `Annotated` carries the fact's limits, and a field with no
default is a required fact. `kind` makes the class a frozen keyword-only dataclass, so mypy checks `Note(status="draft", price=500)`: a wrong fact
name, a wrong value type and a missing required fact are refused by the checker. The one JSON text the front's parser reads
(crates/front/src/definitions.rs) is made from the classes, byte for byte the text sdk/typescript/src/define.ts makes for the same kinds.

    @kind(atom="entity", access="open")
    class Note:
        status: Annotated[Literal["draft", "published"], StateText(shortest=1, longest=20, first="draft", steps=(("draft", "published"),))]
        price: Annotated[int | None, Amount(least=0, most=100_000_000)] = None

    text = definitions(Note)
    db.deploy(text, "sandbox", "the first release")

A text fact that is a state is a `StateText`, so a state is a text by construction; the values a text takes are the `Literal` it is annotated with.
What mypy does not hold, and the decorator refuses when the class is made: a kind with no state or with two, a field with no limits, and a text
fact whose annotation is no `str` or `Literal`. What stays for the front: a fact's name malformed, a name two kinds give different limits, and
every limit the engine's declaration unit refuses.
"""

from __future__ import annotations

import json
import types
from collections.abc import Callable, Sequence
from dataclasses import MISSING, dataclass, fields, is_dataclass, replace
from typing import Annotated, Literal, TypeVar, assert_never, dataclass_transform, get_args, get_origin, get_type_hints

from ._definition_words import CLASS_WORDS, AccessWord, ClassWord, DuplicatesWord, GrantWord, LimitPart, OriginWord, PairsWord, RuleValueTypeWord
from ._definition_words import EffectWord as EffectWord
from ._definition_words import FactTypeWord as FactTypeWord
from ._definition_words import OperatorWord as OperatorWord
from ._words import ComparisonWord
from .base import SregError
from .shelf import Direction, Nested

TextWord = ClassWord
Atom = Literal["entity", "agent"]
Access = AccessWord

DEFAULT_FORMAT: tuple[TextWord, ...] = ("digit", "letter", "space", "punctuation")
"""The classes a text takes when its format is not given: the four the engine named first, so a definition written before the later classes keeps its bytes."""


class DefinitionNotWritable(SregError):
    """A kind or a limit that cannot be written as the definitions file: the field it is on and why."""

    def __init__(self, where: str, why: str) -> None:
        super().__init__(f"{where}: {why}")
        self.where = where


@dataclass(frozen=True, kw_only=True)
class Time:
    """A time, in microseconds since 1970, between `earliest` and `latest`. The value is an int."""

    earliest: int
    latest: int
    sensitive: bool = False
    unique: ComparisonWord | None = None


@dataclass(frozen=True, kw_only=True)
class Amount:
    """An amount in minor units (cents, paisa), between `least` and `most`. The value is an int."""

    least: int
    most: int
    sensitive: bool = False
    unique: ComparisonWord | None = None


@dataclass(frozen=True, kw_only=True)
class YesNo:
    """A yes or no: `allowed` says which a start may state. The value is a bool."""

    allowed: Literal["yes", "no", "either"] = "either"
    sensitive: bool = False
    unique: ComparisonWord | None = None


@dataclass(frozen=True, kw_only=True)
class Text:
    """A text of `shortest` to `longest` characters of the classes `format`; the values are the `Literal` the field is annotated with, any str otherwise."""

    longest: int
    shortest: int = 0
    format: Sequence[TextWord] = DEFAULT_FORMAT
    sensitive: bool = False
    unique: ComparisonWord | None = None


@dataclass(frozen=True, kw_only=True)
class StateText:
    """A text fact that is the kind's state: its limits, the state a unit starts in and the steps (from, to) a unit may take."""

    longest: int
    first: str
    steps: Sequence[tuple[str, str]]
    shortest: int = 0
    format: Sequence[TextWord] = DEFAULT_FORMAT
    sensitive: bool = False
    unique: ComparisonWord | None = None


@dataclass(frozen=True, kw_only=True)
class Bytes:
    """Bytes of `shortest` to `longest` bytes. The value is bytes."""

    longest: int
    shortest: int = 0
    sensitive: bool = False
    unique: ComparisonWord | None = None


@dataclass(frozen=True, kw_only=True)
class Number:
    """A whole number between `least` and `most`. The value is an int."""

    least: int
    most: int
    sensitive: bool = False
    unique: ComparisonWord | None = None


@dataclass(frozen=True, kw_only=True)
class Decimal:
    """A decimal of `scale` digits after the point, between `least` and `most` whole units at that scale. The value is its text, such as "12.50"."""

    scale: int
    least: int
    most: int
    sensitive: bool = False
    unique: ComparisonWord | None = None


Mark = Time | Amount | YesNo | Text | StateText | Bytes | Number | Decimal
"""The limits a fact carries: one case for each type of fact."""

T = TypeVar("T")


def _whole(where: str, given: int) -> str:
    if isinstance(given, bool):
        raise DefinitionNotWritable(where, "a limit is a whole number, not a bool")
    return str(given)


def _quoted(given: str) -> str:
    return json.dumps(given, ensure_ascii=False)


def _part(where: str, name: LimitPart, given: int) -> tuple[LimitPart, str]:
    """One whole-number part of a fact's limits, by its name in the file."""
    return (name, _whole(f"{where}.{name}", given))


def _written(fact_type: FactTypeWord, parts: Sequence[tuple[LimitPart, str]]) -> str:
    """The limits of a fact type as the file writes them: the type, then each part by its name, in the order given."""
    return f'{{"type":"{fact_type}",' + ",".join(f'"{name}":{value}' for name, value in parts) + "}"


def _text_limits(where: str, shortest: int, longest: int, format: Sequence[TextWord], only: tuple[str, ...] | None) -> str:
    # The classes' own order, so the same limits are the same bytes whatever order they were given in.
    classes = [word for word in CLASS_WORDS if word in format]
    choices = '"any"' if only is None else '{"only":' + json.dumps(list(only), ensure_ascii=False, separators=(",", ":")) + "}"
    return _written(
        "text",
        (
            _part(where, "shortest", shortest),
            _part(where, "longest", longest),
            ("format", json.dumps(classes, separators=(",", ":"))),
            ("choices", choices),
        ),
    )


def _limits(where: str, mark: Mark, only: tuple[str, ...] | None) -> str:
    """The limits of a fact as the file writes them, each type its own case."""
    match mark:
        case Time():
            return _written("time", (_part(where, "earliest", mark.earliest), _part(where, "latest", mark.latest)))
        case Amount():
            return _written("amount", (_part(where, "least", mark.least), _part(where, "most", mark.most)))
        case YesNo():
            low, high = {"no": (0, 0), "yes": (1, 1), "either": (0, 1)}[mark.allowed]
            return _written("yes_no", (_part(where, "low", low), _part(where, "high", high)))
        case Text() | StateText():
            return _text_limits(where, mark.shortest, mark.longest, mark.format, only)
        case Bytes():
            return _written("bytes", (_part(where, "shortest", mark.shortest), _part(where, "longest", mark.longest)))
        case Number():
            return _written("number", (_part(where, "least", mark.least), _part(where, "most", mark.most)))
        case Decimal():
            return _written("decimal", (_part(where, "scale", mark.scale), _part(where, "least", mark.least), _part(where, "most", mark.most)))
        case _:
            assert_never(mark)


@dataclass(frozen=True)
class FactMade:
    """One fact of a kind: its name, its limits, whether a start must state it, and the values a text takes."""

    name: str
    mark: Mark
    required: bool
    only: tuple[str, ...] | None

    def json(self) -> str:
        """The fact as the file writes it."""
        sensitive = "true" if self.mark.sensitive else "false"
        required = "true" if self.required else "false"
        unique = "" if self.mark.unique is None else f',"unique":{_quoted(self.mark.unique)}'
        return f'{{"name":{_quoted(self.name)},"sensitive":{sensitive},"required":{required},"limits":{_limits(self.name, self.mark, self.only)}{unique}}}'


# ---- Rules and value of an entity or agent kind.

RuleValueType = RuleValueTypeWord


@dataclass(frozen=True, kw_only=True)
class RuleValue:
    """A stated value of a rule, as the file writes it."""

    type: RuleValueType
    value: int | bool | str


@dataclass(frozen=True, kw_only=True)
class FactOperand:
    fact: str


@dataclass(frozen=True, kw_only=True)
class PresentOperand:
    present: str


@dataclass(frozen=True, kw_only=True)
class StatedOperand:
    stated: str


@dataclass(frozen=True, kw_only=True)
class AgentOfEarlierOperand:
    agent_of_earlier: str


@dataclass(frozen=True, kw_only=True)
class SpanOperand:
    start: str
    end: str


@dataclass(frozen=True, kw_only=True)
class HoldingOperand:
    holding: str


@dataclass(frozen=True, kw_only=True)
class IdentityOperand:
    pass


@dataclass(frozen=True, kw_only=True)
class ActTimeOperand:
    pass


@dataclass(frozen=True, kw_only=True)
class ActAgentOperand:
    pass


@dataclass(frozen=True, kw_only=True)
class ValueOperand:
    value: RuleValue


@dataclass(frozen=True, kw_only=True)
class BoundsOperand:
    low: RuleValue
    high: RuleValue


@dataclass(frozen=True, kw_only=True)
class CheckOperand:
    check: "Rule"


RuleOperand = (
    FactOperand
    | PresentOperand
    | StatedOperand
    | AgentOfEarlierOperand
    | SpanOperand
    | HoldingOperand
    | IdentityOperand
    | ActTimeOperand
    | ActAgentOperand
    | ValueOperand
    | BoundsOperand
    | CheckOperand
)


@dataclass(frozen=True, kw_only=True)
class Rule:
    """One rule of an entity or agent kind: its left operand, its operator and its right operand."""

    left: RuleOperand
    operator: OperatorWord
    right: RuleOperand


@dataclass(frozen=True, kw_only=True)
class KindValue:
    """What an entity kind's units hold: their sides and measures."""

    owe: bool
    hold: bool
    measures: Sequence[str]


def _rule_operand_value(operand: RuleOperand) -> object:
    match operand:
        case FactOperand():
            return {"fact": operand.fact}
        case PresentOperand():
            return {"present": operand.present}
        case StatedOperand():
            return {"stated": operand.stated}
        case AgentOfEarlierOperand():
            return {"agent_of_earlier": operand.agent_of_earlier}
        case SpanOperand():
            return {"span": {"start": operand.start, "end": operand.end}}
        case HoldingOperand():
            return {"holding": operand.holding}
        case IdentityOperand():
            return "identity"
        case ActTimeOperand():
            return "act_time"
        case ActAgentOperand():
            return "act_agent"
        case ValueOperand():
            return {"value": {"type": operand.value.type, "value": operand.value.value}}
        case BoundsOperand():
            return {"bounds": {"low": {"type": operand.low.type, "value": operand.low.value}, "high": {"type": operand.high.type, "value": operand.high.value}}}
        case CheckOperand():
            return {"check": _rule_dict(operand.check)}
        case _:
            assert_never(operand)


def _rule_dict(rule: Rule) -> dict[str, object]:
    return {"left": _rule_operand_value(rule.left), "operator": rule.operator, "right": _rule_operand_value(rule.right)}


# ---- Membership kinds.

@dataclass(frozen=True, kw_only=True)
class AnyCount:
    pass


@dataclass(frozen=True, kw_only=True)
class AtLeastCount:
    n: int


@dataclass(frozen=True, kw_only=True)
class AtMostCount:
    n: int


@dataclass(frozen=True, kw_only=True)
class BetweenCount:
    low: int
    high: int


Count = AnyCount | AtLeastCount | AtMostCount | BetweenCount


def _count_dict(count: Count) -> dict[str, object]:
    match count:
        case AnyCount():
            return {"type": "any"}
        case AtLeastCount():
            return {"type": "at_least", "n": count.n}
        case AtMostCount():
            return {"type": "at_most", "n": count.n}
        case BetweenCount():
            return {"type": "between", "low": count.low, "high": count.high}
        case _:
            assert_never(count)


@dataclass(frozen=True, kw_only=True)
class MembershipCount:
    """The rule for one pair of a node state and a member state."""

    node_state: str
    member_state: str
    per_node: Count
    per_member: Count


@dataclass(frozen=True, kw_only=True)
class Membership:
    """What a membership kind's file part declares: its states, member kinds, count rules per pair and pair rules."""

    node_states: Sequence[str]
    member_states: Sequence[str]
    member_kinds: Sequence[str]
    counts: Sequence[MembershipCount]
    pairs: PairsWord
    duplicates: DuplicatesWord
    direction: Direction


def _direction_word(direction: Direction) -> object:
    """The direction as the front's parser reads it: "flat", or {"nested": "<the inner node's kind>"}."""
    if isinstance(direction, Nested):
        return {"nested": direction.inner}
    return direction


def _membership_dict(part: Membership) -> dict[str, object]:
    counts = [{"node_state": c.node_state, "member_state": c.member_state, "per_node": _count_dict(c.per_node), "per_member": _count_dict(c.per_member)} for c in part.counts]
    return {
        "node_states": list(part.node_states),
        "member_states": list(part.member_states),
        "member_kinds": list(part.member_kinds),
        "counts": counts,
        "pairs": part.pairs,
        "duplicates": part.duplicates,
        "direction": _direction_word(part.direction),
    }


# ---- Operation kinds.

OperationGrant = GrantWord


@dataclass(frozen=True, kw_only=True)
class UnitParameter:
    unit: str


@dataclass(frozen=True, kw_only=True)
class OperationParameter:
    name: str
    type: FactTypeWord | UnitParameter


@dataclass(frozen=True, kw_only=True)
class Bind:
    fact: str
    parameter: str


@dataclass(frozen=True, kw_only=True)
class StartStep:
    unit: str
    kind: str
    facts: Sequence[Bind] = ()


@dataclass(frozen=True, kw_only=True)
class JoinStep:
    kind: str
    first: str
    others: Sequence[str]
    facts: Sequence[Bind] = ()


@dataclass(frozen=True, kw_only=True)
class JoinNamedStep:
    node: str
    kind: str
    first: str
    others: Sequence[str]
    facts: Sequence[Bind] = ()


@dataclass(frozen=True, kw_only=True)
class StateStep:
    unit: str
    facts: Sequence[Bind] = ()


@dataclass(frozen=True, kw_only=True)
class RetractStep:
    unit: str
    facts: Sequence[Bind] = ()


@dataclass(frozen=True, kw_only=True)
class LeaveStep:
    unit: str
    node: str


@dataclass(frozen=True, kw_only=True)
class TransferStep:
    from_parameter: str
    to_parameter: str
    currency: str
    amount: str


OperationStep = StartStep | JoinStep | JoinNamedStep | StateStep | RetractStep | LeaveStep | TransferStep


@dataclass(frozen=True, kw_only=True)
class OperationAttribute:
    name: str
    sensitive: bool


@dataclass(frozen=True)
class BuiltKind:
    """A kind of any other atom, its JSON text already formed."""

    text: str

    def json(self) -> str:
        return self.text


def _binds_dict(binds: Sequence[Bind]) -> list[dict[str, str]]:
    return [{"fact": b.fact, "parameter": b.parameter} for b in binds]


def _parameter_dict(parameter: OperationParameter) -> dict[str, object]:
    if isinstance(parameter.type, UnitParameter):
        return {"name": parameter.name, "type": {"unit": parameter.type.unit}}
    return {"name": parameter.name, "type": parameter.type}


def _step_dict(step: OperationStep) -> dict[str, object]:
    match step:
        case StartStep():
            return {"start": {"unit": step.unit, "kind": step.kind, "facts": _binds_dict(step.facts)}}
        case JoinStep():
            return {"join": {"kind": step.kind, "first": step.first, "others": list(step.others), "facts": _binds_dict(step.facts)}}
        case JoinNamedStep():
            return {"join_named": {"node": step.node, "kind": step.kind, "first": step.first, "others": list(step.others), "facts": _binds_dict(step.facts)}}
        case StateStep():
            return {"state": {"unit": step.unit, "facts": _binds_dict(step.facts)}}
        case RetractStep():
            return {"retract": {"unit": step.unit, "facts": _binds_dict(step.facts)}}
        case LeaveStep():
            return {"leave": {"unit": step.unit, "node": step.node}}
        case TransferStep():
            return {"transfer": {"from": step.from_parameter, "to": step.to_parameter, "currency": step.currency, "amount": step.amount}}
        case _:
            assert_never(step)


def _json_any(value: object) -> str:
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"))


def operation_kind(
    name: str,
    *,
    access: Access,
    grant: OperationGrant,
    parameters: Sequence[OperationParameter],
    steps: Sequence[OperationStep],
    attributes: Sequence[OperationAttribute],
) -> BuiltKind:
    """An operation kind named `name` with its access, grant, parameters, steps and attributes."""
    operation: dict[str, object] = {
        "name": name,
        "grant": grant,
        "parameters": [_parameter_dict(each) for each in parameters],
        "steps": [_step_dict(each) for each in steps],
        "attributes": [{"name": a.name, "sensitive": a.sensitive} for a in attributes],
    }
    top: dict[str, object] = {
        "name": name,
        "atom": "operation",
        "access": access,
        "state": "",
        "first": "",
        "steps": [],
        "facts": [],
        "operation": operation,
    }
    return BuiltKind(_json_any(top))


# ---- Trigger kinds.

TriggerOriginType = OriginWord


@dataclass(frozen=True, kw_only=True)
class PeriodDue:
    first: int
    period: int


@dataclass(frozen=True, kw_only=True)
class FactDue:
    name: str


TriggerDue = PeriodDue | FactDue


@dataclass(frozen=True, kw_only=True)
class TriggerSource:
    parameter: str
    fact: str


@dataclass(frozen=True, kw_only=True)
class TriggerCall:
    operation: str
    target: str
    stated: str
    sources: Sequence[TriggerSource] = ()


@dataclass(frozen=True, kw_only=True)
class SignedOrigin:
    pass


@dataclass(frozen=True, kw_only=True)
class ScheduledOrigin:
    follows: str
    due: TriggerDue
    calls: TriggerCall


@dataclass(frozen=True, kw_only=True)
class ReactingOrigin:
    follows: str
    calls: TriggerCall


TriggerOrigin = SignedOrigin | ScheduledOrigin | ReactingOrigin


@dataclass(frozen=True, kw_only=True)
class TriggerFact:
    name: str
    sensitive: bool


def _due_dict(due: TriggerDue) -> dict[str, object]:
    match due:
        case PeriodDue():
            return {"type": "period", "first": due.first, "period": due.period}
        case FactDue():
            return {"type": "fact", "name": due.name}
        case _:
            assert_never(due)


def _call_dict(call: TriggerCall) -> dict[str, object]:
    return {
        "operation": call.operation,
        "target": call.target,
        "stated": call.stated,
        "sources": [{"parameter": s.parameter, "fact": s.fact} for s in call.sources],
    }


def _origin_dict(origin: TriggerOrigin) -> dict[str, object]:
    match origin:
        case SignedOrigin():
            return {"type": "signed"}
        case ScheduledOrigin():
            return {"type": "scheduled", "follows": origin.follows, "due": _due_dict(origin.due), "calls": _call_dict(origin.calls)}
        case ReactingOrigin():
            return {"type": "reacting", "follows": origin.follows, "calls": _call_dict(origin.calls)}
        case _:
            assert_never(origin)


def trigger_kind(name: str, *, origin: TriggerOrigin, facts: Sequence[TriggerFact] = ()) -> BuiltKind:
    """A trigger kind named `name` with the origin and facts it states."""
    trigger: dict[str, object] = {"name": name, "origin": _origin_dict(origin), "facts": [{"name": f.name, "sensitive": f.sensitive} for f in facts]}
    top: dict[str, object] = {
        "name": name,
        "atom": "trigger",
        "access": "closed",
        "state": "",
        "first": "",
        "steps": [],
        "facts": [],
        "trigger": trigger,
    }
    return BuiltKind(_json_any(top))


# ---- The kind record.


@dataclass(frozen=True)
class KindMade:
    """A kind as the classes make it: its name, atom, access, state and facts."""

    name: str
    atom: str
    access: Access
    state_fact: str
    first: str
    steps: tuple[tuple[str, str], ...]
    facts: tuple[FactMade, ...]
    value: KindValue | None = None
    rules: tuple[Rule, ...] = ()
    membership: Membership | None = None
    effects: tuple[EffectWord, ...] | None = None

    def json(self) -> str:
        """The kind as the file writes it, in the file's order of parts."""
        steps = ",".join(f'{{"from":{_quoted(origin)},"to":{_quoted(target)}}}' for origin, target in self.steps)
        facts = ",".join(each.json() for each in self.facts)
        extra = ""
        if self.value is not None:
            extra += ',"value":' + _json_any({"owe": self.value.owe, "hold": self.value.hold, "measures": list(self.value.measures)})
        if self.rules:
            extra += ',"rules":[' + ",".join(_json_any(_rule_dict(rule)) for rule in self.rules) + "]"
        if self.membership is not None:
            extra += ',"membership":' + _json_any(_membership_dict(self.membership))
        if self.effects is not None:
            extra += ',"effects":' + _json_any(list(self.effects))
        return (
            f'{{"name":{_quoted(self.name)},"atom":"{self.atom}","access":"{self.access}","state":{_quoted(self.state_fact)},'
            f'"first":{_quoted(self.first)},"steps":[{steps}],"facts":[{facts}]{extra}}}'
        )


class KindNotDefined(SregError):
    """A class given as a kind was not made one by `kind`."""

    def __init__(self, name: str) -> None:
        super().__init__(f"{name} is not a kind: it is not decorated with kind(...)")


_MADE: dict[type[object], KindMade] = {}


def made(cls: type[object]) -> KindMade:
    """The kind `cls` was made into by `kind`."""
    found = _MADE.get(cls)
    if found is None:
        raise KindNotDefined(cls.__name__)
    return found


def _literal_values(given: object) -> tuple[str, ...] | None:
    """The values of a `Literal` annotation (or of its optional form), None for a plain str."""
    if get_origin(given) is Literal:
        values = get_args(given)
        if not all(isinstance(each, str) for each in values):
            raise DefinitionNotWritable("Literal", "a text fact's values are all str")
        return tuple(str(each) for each in values)
    if isinstance(given, types.UnionType):
        members = [each for each in get_args(given) if each is not type(None)]
        if len(members) == 1:
            return _literal_values(members[0])
    return None


def _read(cls: type[object], atom: str, access: Access) -> KindMade:
    if not is_dataclass(cls):
        raise KindNotDefined(cls.__name__)
    hints = get_type_hints(cls, include_extras=True)
    facts: list[FactMade] = []
    state: tuple[str, StateText] | None = None
    for each in fields(cls):
        hint = hints[each.name]
        if get_origin(hint) is not Annotated:
            raise DefinitionNotWritable(f"{cls.__name__}.{each.name}", "a fact's annotation is Annotated[type, limits]")
        arguments = get_args(hint)
        marks = [meta for meta in arguments[1:] if isinstance(meta, (Time, Amount, YesNo, Text, StateText, Bytes, Number, Decimal))]
        if len(marks) != 1:
            raise DefinitionNotWritable(f"{cls.__name__}.{each.name}", "a fact carries exactly one of Time, Amount, YesNo, Text, StateText, Bytes, Number or Decimal")
        mark = marks[0]
        if isinstance(mark, StateText):
            if state is not None:
                raise DefinitionNotWritable(cls.__name__, "a kind has one state: a second StateText is on " + each.name)
            state = (each.name, mark)
        only = _literal_values(arguments[0]) if isinstance(mark, (Text, StateText)) else None
        required = each.default is MISSING and each.default_factory is MISSING
        facts.append(FactMade(each.name, mark, required, only))
    if state is None:
        raise DefinitionNotWritable(cls.__name__, "a kind has a state: one fact is a StateText")
    state_fact, stated = state
    steps = tuple((origin, target) for origin, target in stated.steps)
    return KindMade(cls.__name__, atom, access, state_fact, stated.first, steps, tuple(facts))


@dataclass_transform(kw_only_default=True, frozen_default=True)
def kind(
    *,
    atom: Atom,
    access: Access,
    value: KindValue | None = None,
    rules: Sequence[Rule] = (),
) -> Callable[[type[T]], type[T]]:
    """Makes the class a kind named as the class is: a frozen keyword-only dataclass whose fields are its facts."""

    def decorate(cls: type[T]) -> type[T]:
        record = dataclass(frozen=True, kw_only=True)(cls)
        _MADE[record] = replace(_read(record, atom, access), value=value, rules=tuple(rules))
        return record

    return decorate


@dataclass_transform(kw_only_default=True, frozen_default=True)
def membership_kind(*, access: Access, membership: Membership) -> Callable[[type[T]], type[T]]:
    """Makes the class a membership kind: its fields are its node's facts, one StateText its state."""

    def decorate(cls: type[T]) -> type[T]:
        record = dataclass(frozen=True, kw_only=True)(cls)
        _MADE[record] = replace(_read(record, "membership", access), membership=membership)
        return record

    return decorate


@dataclass_transform(kw_only_default=True, frozen_default=True)
def transaction_kind(*, access: Access, effects: Sequence[EffectWord]) -> Callable[[type[T]], type[T]]:
    """Makes the class a transaction kind: its fields are its facts, one StateText its state."""

    def decorate(cls: type[T]) -> type[T]:
        record = dataclass(frozen=True, kw_only=True)(cls)
        _MADE[record] = replace(_read(record, "transaction", access), effects=tuple(effects))
        return record

    return decorate


def definitions(*kinds: type[object] | BuiltKind) -> str:
    """The definitions file's text of the kinds, in the order given: the same kinds always make the same bytes."""
    parts = [each.json() if isinstance(each, BuiltKind) else made(each).json() for each in kinds]
    return '{"kinds":[' + ",".join(parts) + "]}"
