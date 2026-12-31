//! Reads whether what stands breaks one held kind version.

use crate::kind_rules::act_plan::{Block, Pinning, Standing, Stated, modding};
use crate::kind_rules::judge::unnamed::Unnamed;
use crate::kind_rules::kinds::{Held, HeldKind, HeldState, StateOf, Subject};
use crate::kind_rules::refusal::Rule;
use base::id::Uuid;
use record::start::Under;
use std::collections::BTreeMap;

/// The judge's own reads of a held kind version: what it asks of a membership kind's nodes and of a unit's state.
pub(super) trait Judging {
    /// The nodes of `nodes` when, held under `pin` at `time`, they break this membership kind's rules as they stand together: all of
    /// them, or none when they hold. A rule of the kind that refuses them (`Rule::Unit` with the kind unit's own refusal, or with the
    /// operators' refusal of a rule that cannot be read, which the kind holds as not held) is what breaking is. A refusal the kind
    /// passes up from a unit below it, the abstract unit, the record unit, the action unit or the transaction unit (a time, an amount,
    /// a reason), is no rule of the kind: it stops the read and is carried whole, as is any other refusal, never counted as a node that
    /// blocks. Each passed case is named, so a unit the kind comes to pass up is a case here before it can be counted.
    ///
    /// # Errors
    /// A refusal of `Held::checks` other than the kind's own.
    fn broken_by(&self, pin: &Under, nodes: BTreeMap<Uuid, unit::membership::Node>, time: i64) -> Result<Vec<(Uuid, unit::refusal::Refusal)>, Rule>;

    /// The attribute the unit `unit` states its state by, as the kind it is held to reads it: its pin's kind, as the unit's own mod
    /// modifies it (a mod may turn the state attribute), read by the class of `self`. Every unit must have a kind (founder-rulings.md,
    /// atoms-and-units), so a unit the standing holds under no kind property (a grant node, or an id it does not hold) is refused
    /// `UnitWithoutKind`, never read under `self`'s own attribute.
    ///
    /// # Errors
    /// `UnitWithoutKind` for a unit with no pin; the refusal of `modding`; `UnitOfNoKindInForce` for a kind with no state.
    fn state_of(&self, unit: Uuid, standing: &impl Standing) -> Result<Uuid, Rule>;

    /// The units pinned to `name` whose state, stated under the attribute the kind each is held to reads it by (`state_of`: a modded
    /// unit's own mod's), this version does not name: a modded unit is judged by what it is held to, so a mod that turned the state
    /// attribute is no unit that states no state.
    ///
    /// # Errors
    /// The refusal of a mod that cannot be read by the class of `self`, whole; `NodeStateUnreadable` for a state stated in a value that
    /// is no text. A unit whose state cannot be read is refused, never counted as one that blocks.
    fn unnamed(&self, name: &str, standing: &impl Standing) -> Result<Vec<Unnamed>, Rule>;
}

impl Judging for Held {
    fn broken_by(&self, pin: &Under, nodes: BTreeMap<Uuid, unit::membership::Node>, time: i64) -> Result<Vec<(Uuid, unit::refusal::Refusal)>, Rule> {
        let ids: Vec<Uuid> = nodes.keys().copied().collect();
        match self.checks(&Subject::Nodes(&Block::of(pin.clone(), nodes, BTreeMap::new())), time) {
            Ok(()) => Ok(Vec::new()),
            Err(
                passed @ Rule::Unit(
                    unit::refusal::Refusal::Unit(_)
                    | unit::refusal::Refusal::Record(_)
                    | unit::refusal::Refusal::Action(_)
                    | unit::refusal::Refusal::Transaction(_),
                ),
            ) => Err(passed),
            // The kind's own refusal of a rule, or the operators' refusal of a rule that cannot be read: the nodes break the kind.
            Err(Rule::Unit(
                refusal @ (unit::refusal::Refusal::Operator(_)
                | unit::refusal::Refusal::BodyMalformed
                | unit::refusal::Refusal::ClassUnknown
                | unit::refusal::Refusal::ClassMismatch
                | unit::refusal::Refusal::VersionGap
                | unit::refusal::Refusal::AttributeRepeated
                | unit::refusal::Refusal::AttributeNotInKind
                | unit::refusal::Refusal::FactValueRepeated
                | unit::refusal::Refusal::StateMissing
                | unit::refusal::Refusal::FactFixed
                | unit::refusal::Refusal::FinalStateReopened
                | unit::refusal::Refusal::StepRepeated
                | unit::refusal::Refusal::StateUnknown
                | unit::refusal::Refusal::StartStateWrong
                | unit::refusal::Refusal::TransitionRefused
                | unit::refusal::Refusal::MeasureRepeated
                | unit::refusal::Refusal::MeasureNotInKind
                | unit::refusal::Refusal::DesignInconsistent
                | unit::refusal::Refusal::NodeSizeWrong
                | unit::refusal::Refusal::MemberDegreeWrong
                | unit::refusal::Refusal::MemberCountWrong
                | unit::refusal::Refusal::NestingBroken
                | unit::refusal::Refusal::InnerKindNotDeclared
                | unit::refusal::Refusal::PairRepeated
                | unit::refusal::Refusal::CountImpossible
                | unit::refusal::Refusal::RuleMissing
                | unit::refusal::Refusal::RuleRepeated
                | unit::refusal::Refusal::RuleOutsideNode
                | unit::refusal::Refusal::StateRepeated
                | unit::refusal::Refusal::StatesNone
                | unit::refusal::Refusal::MemberRepeated
                | unit::refusal::Refusal::MemberAbsent
                | unit::refusal::Refusal::NodeUnknown
                | unit::refusal::Refusal::NodeDuplicated
                | unit::refusal::Refusal::ModKindWrong
                | unit::refusal::Refusal::Unsatisfiable
                | unit::refusal::Refusal::ValueNotDeclared
                | unit::refusal::Refusal::MarkUnknown
                | unit::refusal::Refusal::SentMarkUnknown
                | unit::refusal::Refusal::ComparisonUnknown
                | unit::refusal::Refusal::ParameterRepeated
                | unit::refusal::Refusal::ParameterUnknown
                | unit::refusal::Refusal::ParameterUnused
                | unit::refusal::Refusal::ExpansionEmpty
                | unit::refusal::Refusal::StepNotAPrimitive
                | unit::refusal::Refusal::GrantNotInExpansion
                | unit::refusal::Refusal::ArgumentMissing
                | unit::refusal::Refusal::ArgumentUnknown
                | unit::refusal::Refusal::ArgumentTypeWrong
                | unit::refusal::Refusal::TransactionEmpty
                | unit::refusal::Refusal::EffectNotAllowed
                | unit::refusal::Refusal::EffectsNone
                | unit::refusal::Refusal::GuardNotTimed
                | unit::refusal::Refusal::AccessUnknown
                | unit::refusal::Refusal::UnitUnknown
                | unit::refusal::Refusal::UnitRepeated
                | unit::refusal::Refusal::AmountNotAnAmount
                | unit::refusal::Refusal::StepStatesNothing
                | unit::refusal::Refusal::JoinHoldsNoState
                | unit::refusal::Refusal::MemberKindNotDeclared
                | unit::refusal::Refusal::LinkRepeated
                | unit::refusal::Refusal::CalledNotHeld
                | unit::refusal::Refusal::CallCycle
                | unit::refusal::Refusal::CallDepthOver
                | unit::refusal::Refusal::OptionalOutsideGuard
                | unit::refusal::Refusal::ItemTypeWrong
                | unit::refusal::Refusal::GuardNotOptional
                | unit::refusal::Refusal::EachNotOverList
                | unit::refusal::Refusal::ListWithoutField),
            )) => Ok(ids.into_iter().map(|node| (node, refusal.clone())).collect()),
            Err(other) => Err(other),
        }
    }

    fn state_of(&self, unit: Uuid, standing: &impl Standing) -> Result<Uuid, Rule> {
        let state = match standing.pin_of(unit) {
            Pinning::Under(pin) => modding(&pin, self)?.state(),
            Pinning::GrantNode | Pinning::UnknownUnit => return Err(Rule::UnitWithoutKind),
        };
        match state {
            StateOf::By(attribute) => Ok(attribute),
            StateOf::Stateless => Err(Rule::UnitOfNoKindInForce),
        }
    }

    fn unnamed(&self, name: &str, standing: &impl Standing) -> Result<Vec<Unnamed>, Rule> {
        let mut found = Vec::new();
        for unit in standing.units_pinned(name) {
            let attribute = self.state_of(unit, standing)?;
            let state = match standing.fact(unit, attribute) {
                Stated::Holds(value) => value,
                Stated::NeverStated | Stated::TakenBack | Stated::Sealed(..) => return Err(Rule::NodeStateUnreadable),
            };
            let stated = state.text_or(Rule::NodeStateUnreadable)?;
            if !self.names_state(stated) {
                found.push(Unnamed { unit, attribute, state: stated.to_owned() });
            }
        }
        Ok(found)
    }
}
