//! Judges what breaks a unit or a node against the version moved to.

use crate::kind_rules::kinds::{Held, HeldKind, HeldState};
use crate::kind_rules::suggest::breaks::Breaks;
use crate::kind_rules::suggest::limit::Limit;
use crate::kind_rules::suggest::said::Said;
use base::id::Uuid;
use std::collections::BTreeMap;
use unit::membership::{Membership, Node};
use unit::refusal::Refusal as KindRefusal;

impl Breaks {
    /// The cause for a unit standing in the state `state`, stated under `attribute`, that the version `moved` does not name: the
    /// states it names, and those one step takes the unit to from `state`, by the version `left` or the version `moved`.
    #[must_use]
    pub fn state_of(left: &Held, moved: &Held, attribute: Uuid, state: &str) -> Self {
        let named = moved.named_states();
        let reachable = named.iter().filter(|to| left.step(state, to).is_ok() || moved.step(state, to).is_ok()).cloned().collect();
        Self::StateNotNamed { attribute, state: Said::of(left, moved, attribute, state), named, reachable }
    }

    /// The cause for the node `node`, which `refusal` (the version `body` moved to refuses it with) says breaks the version: judged
    /// among `considered`, the nodes the refusal was given for, with the state each member `states` stands in. A refusal no finer case
    /// names, or one whose finer case the nodes do not show, is `Refused`, with the refusal whole.
    #[must_use]
    pub fn of_node(refusal: KindRefusal, node: Uuid, considered: &BTreeMap<Uuid, Node>, states: &BTreeMap<Uuid, String>, body: &Membership, left: &Held, moved: &Held) -> Self {
        let finer = match refusal.clone() {
            KindRefusal::StateUnknown => Self::unnamed_state(node, considered, states, body, left, moved),
            KindRefusal::NodeSizeWrong => Self::size_outside(node, considered, states, body),
            KindRefusal::MemberDegreeWrong => Self::degree_outside(node, considered, states, body),
            KindRefusal::PairRepeated => Some(Self::PairRepeated),
            KindRefusal::NodeDuplicated => Some(Self::NodesAlike),
            KindRefusal::Operator(rule) => Some(Self::RuleNotHeld(rule)),
            KindRefusal::Unit(_)
            | KindRefusal::Record(_)
            | KindRefusal::UniqueKeyEmpty
            | KindRefusal::Action(_)
            | KindRefusal::Transaction(_)
            | KindRefusal::BodyMalformed
            | KindRefusal::ClassUnknown
            | KindRefusal::ClassMismatch
            | KindRefusal::VersionGap
            | KindRefusal::AttributeRepeated
            | KindRefusal::AttributeNotInKind
            | KindRefusal::BusinessDateRepeated
            | KindRefusal::FactValueRepeated
            | KindRefusal::StateMissing
            | KindRefusal::FactFixed
            | KindRefusal::FinalStateReopened
            | KindRefusal::StepRepeated
            | KindRefusal::StartStateWrong
            | KindRefusal::TransitionRefused
            | KindRefusal::MeasureRepeated
            | KindRefusal::MeasureNotInKind
            | KindRefusal::DesignInconsistent
            | KindRefusal::CountImpossible
            | KindRefusal::MemberCountWrong
            | KindRefusal::NestingBroken
            | KindRefusal::InnerKindNotDeclared
            | KindRefusal::RuleMissing
            | KindRefusal::RuleRepeated
            | KindRefusal::RuleOutsideNode
            | KindRefusal::StateRepeated
            | KindRefusal::StatesNone
            | KindRefusal::MemberRepeated
            | KindRefusal::MemberAbsent
            | KindRefusal::NodeUnknown
            | KindRefusal::ModKindWrong
            | KindRefusal::Unsatisfiable
            | KindRefusal::ValueNotDeclared
            | KindRefusal::MarkUnknown
            | KindRefusal::SentMarkUnknown
            | KindRefusal::ComparisonUnknown
            | KindRefusal::ParameterRepeated
            | KindRefusal::ParameterUnknown
            | KindRefusal::ParameterUnused
            | KindRefusal::ExpansionEmpty
            | KindRefusal::StepNotAPrimitive
            | KindRefusal::GrantNotInExpansion
            | KindRefusal::ArgumentMissing
            | KindRefusal::ArgumentUnknown
            | KindRefusal::ArgumentTypeWrong
            | KindRefusal::TransactionEmpty
            | KindRefusal::EffectNotAllowed
            | KindRefusal::EffectsNone
            | KindRefusal::GuardNotTimed
            | KindRefusal::AccessUnknown
            | KindRefusal::UnitUnknown
            | KindRefusal::UnitRepeated
            | KindRefusal::AmountNotAnAmount
            | KindRefusal::StepStatesNothing
            | KindRefusal::JoinHoldsNoState
            | KindRefusal::MemberKindNotDeclared
            | KindRefusal::LinkRepeated
            | KindRefusal::CalledNotHeld
            | KindRefusal::CallCycle
            | KindRefusal::CallDepthOver
            | KindRefusal::OptionalOutsideGuard
            | KindRefusal::ItemTypeWrong
            | KindRefusal::GuardNotOptional
            | KindRefusal::EachNotOverList
            | KindRefusal::ListWithoutField => None,
        };
        match finer {
            Some(cause) => cause,
            None => Self::Refused(refusal),
        }
    }

    /// The state of the node or of a member of it that the version does not name, when one stands so.
    fn unnamed_state(node: Uuid, considered: &BTreeMap<Uuid, Node>, states: &BTreeMap<Uuid, String>, body: &Membership, left: &Held, moved: &Held) -> Option<Self> {
        let held = considered.get(&node)?;
        if !body.node_states().contains(held.state()) {
            return Some(Self::NodeStateNotNamed { attribute: body.state(), state: Said::of(left, moved, body.state(), held.state()), named: body.node_states().iter().cloned().collect() });
        }
        for member in held.members() {
            let state = states.get(&member)?;
            if !body.member_states().contains(state) {
                return Some(Self::MemberStateNotNamed { member, state: Said::of(left, moved, body.state(), state), named: body.member_states().iter().cloned().collect() });
            }
        }
        None
    }

    /// The members of one state the node holds in a number its rule does not allow, when one does.
    fn size_outside(node: Uuid, considered: &BTreeMap<Uuid, Node>, states: &BTreeMap<Uuid, String>, body: &Membership) -> Option<Self> {
        let held = considered.get(&node)?;
        for member_state in body.member_states() {
            let (per_node, _per_member) = body.rule(held.state(), member_state)?;
            let count = held.members().filter(|member| states.get(member).is_some_and(|state| state == member_state)).count();
            if !per_node.holds(count) {
                return Some(Self::NodeHoldsOutsideLimit { node_state: held.state().to_owned(), member_state: member_state.clone(), held: count, limit: Limit::of(&per_node) });
            }
        }
        None
    }

    /// The member of the node that is in a number of nodes of one state its rule does not allow, when one is.
    fn degree_outside(node: Uuid, considered: &BTreeMap<Uuid, Node>, states: &BTreeMap<Uuid, String>, body: &Membership) -> Option<Self> {
        let held = considered.get(&node)?;
        for member in held.members() {
            let member_state = states.get(&member)?;
            for node_state in body.node_states() {
                let (_per_node, per_member) = body.rule(node_state, member_state)?;
                let count = considered.values().filter(|each| each.state() == node_state && each.members().any(|inside| inside == member)).count();
                if !per_member.holds(count) {
                    return Some(Self::MemberInOutsideLimit { member, node_state: node_state.clone(), member_state: member_state.clone(), held: count, limit: Limit::of(&per_member) });
                }
            }
        }
        None
    }
}
