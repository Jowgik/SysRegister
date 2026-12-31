"""The acts a deploy's answer asks the developer to sign (crates/front/src/deploy.rs; ADR 0005 section 5).

The front holds no developer's secret, so a deploy is a reconciliation the SDK drives: each call carries the file's text and the acts
signed so far, which the front applies in order, and its answer says what was applied, what the engine refused, which kinds wait for
the sealer and which acts are left to sign. The answer is in `answers`, made from the contract, and is named here as before; every
alternative of it is a case of a type matched in full. The one act a deploy signs that no step asks for moves the end of a deprecated
kind, which the developer alone decides.
"""

from __future__ import annotations

from .answers import (
    AppliedAct as AppliedAct,
    DeclareFacts as DeclareFacts,
    DeclareKind as DeclareKind,
    DeployAnswer as DeployAnswer,
    DeployRefusal as DeployRefusal,
    DeprecateKind as DeprecateKind,
    KeepKind as KeepKind,
    KindEnd as KindEnd,
    KindEnds as KindEnds,
    Move as Move,
    MoveRefused as MoveRefused,
    NoDeployRefusal as NoDeployRefusal,
    Step as Step,
    deploy_answer_of as deploy_answer_of,
)
from .base import SregError
from .carried import CarriedVersion, Declared, Moved, carried_facts
from .claim import Signer
from .command import Content, FactDeclared, MeasureDeclared, SignedCommand, empty_content, sign_command
from .declaration import FactDeclaration
from .definitions import Defined, declaration_of, fact_name_of
from .ids import Id
from .kind_end import AskedEnd, Deprecated, EndsAt, Kept, end_facts


class StepAttributeUnknown(SregError):
    """A step names an attribute the definitions the deploy was asked of do not declare."""

    def __init__(self, attribute: Id) -> None:
        super().__init__(f"a deploy step asks to declare the attribute {attribute}, which the definitions do not declare")
        self.attribute = attribute


class StepWallForeign(SregError):
    """A step is for a wall that is neither the project nor the wall the deploy moves: it is not signed."""

    def __init__(self, wall: Id) -> None:
        super().__init__(f"a deploy step is for the wall {wall}, which is neither the project nor the wall the deploy moves")
        self.wall = wall


def step_command(step: Step, signer: Signer, defined: Defined) -> SignedCommand:
    """The act a step asks for, signed by `signer`, which signs for the step's wall (`StepAnswer::command`)."""
    content = empty_content(step.reason)
    match step:
        case DeclareFacts(_, _, _, attributes):
            declarations: list[FactDeclared | MeasureDeclared] = []
            for attribute in attributes:
                declaration = declaration_of(defined, attribute)
                if declaration is not None:
                    name = fact_name_of(defined, attribute)
                    declarations.append(FactDeclared(declaration if name is None else FactDeclaration(declaration.attribute, declaration.limits, declaration.need, name)))
                    continue
                measure = next((each.measure for each in defined.measures if each.measure == attribute), None)
                if measure is None:
                    raise StepAttributeUnknown(attribute)
                declarations.append(MeasureDeclared(measure))
            return sign_command(signer, Content(content.transaction, content.reason, declarations=tuple(declarations)))
        case DeclareKind(_, project, _, kind, version, class_number, body):
            facts = carried_facts(Declared(), CarriedVersion(project, kind, version, class_number, body))
            return sign_command(signer, Content(content.transaction, content.reason, action_facts=tuple(facts)))
        case Move(_, project, _, kind, version, class_number, body, declaring):
            facts = carried_facts(Moved(declaring), CarriedVersion(project, kind, version, class_number, body))
            return sign_command(signer, Content(content.transaction, content.reason, action_facts=tuple(facts)))
        case DeprecateKind(_, _, _, kind):
            return sign_command(signer, Content(content.transaction, content.reason, action_facts=end_facts(kind, Deprecated())))
        case KeepKind(_, _, _, kind):
            return sign_command(signer, Content(content.transaction, content.reason, action_facts=end_facts(kind, Kept())))


def end_command(end: AskedEnd, signer: Signer, reason: str) -> SignedCommand:
    """The act that moves the end of a deprecated kind to `end.at`, signed by `signer`, the wall's, for `reason`, the deploy's."""
    content = empty_content(reason)
    return sign_command(signer, Content(content.transaction, content.reason, action_facts=end_facts(end.kind, EndsAt(end.at))))
