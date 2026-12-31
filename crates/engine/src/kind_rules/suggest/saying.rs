//! Says a suggestion in words.

use crate::kind_rules::suggest::breaks::Breaks;
use crate::kind_rules::suggest::limit::Limit;
use crate::kind_rules::suggest::said::Said;
use crate::kind_rules::suggest::suggestion::Suggestion;
use base::time::Date;
use unit::membership::Top;

impl Said {
    /// The words of it.
    fn words(&self) -> String {
        match self {
            Self::Value(state) => format!("`{state}`"),
            Self::Withheld => String::from("(a sensitive value, not said)"),
        }
    }
}

impl Limit {
    /// The words of it: `[a, b]`, or `[a, no most]`.
    fn words(&self) -> String {
        match self.highest {
            Top::Unbounded => format!("[{}, no most]", self.lowest),
            Top::AtMost(most) => format!("[{}, {most}]", self.lowest),
        }
    }
}

impl Suggestion {
    /// What breaks and the change that brings it to the version moved to, in words. A sensitive value is never in them.
    #[must_use]
    pub fn says(&self) -> String {
        let unit = self.unit;
        match &self.breaks {
            Breaks::StateNotNamed { attribute, state, named, reachable } => format!(
                "{unit}: its state {} (fact {attribute}) is not in the new version: change it to one of {named:?}, of which one step reaches {reachable:?}",
                state.words()
            ),
            Breaks::NodeStateNotNamed { attribute, state, named } => {
                format!("{unit}: its node state {} (fact {attribute}) is not in the new version: change it to one of {named:?}", state.words())
            }
            Breaks::MemberStateNotNamed { member, state, named } => {
                format!("{unit}: its member {member} stands in {}, which the new version does not name: change it to one of {named:?}", state.words())
            }
            Breaks::NodeHoldsOutsideLimit { node_state, member_state, held, limit } => format!(
                "{unit}: in state `{node_state}` it holds {held} members in state `{member_state}`, out of the new limit {}: join or leave members until it holds a number inside it",
                limit.words()
            ),
            Breaks::MemberInOutsideLimit { member, node_state, member_state, held, limit } => format!(
                "{unit}: its member {member}, in state `{member_state}`, is in {held} nodes in state `{node_state}`, out of the new limit {}: join or leave until it is in a number inside it",
                limit.words()
            ),
            Breaks::PairRepeated => format!("{unit}: it holds a pair of members that another node holds: leave one of the two from one of the nodes"),
            Breaks::NodesAlike => format!("{unit}: it holds the same members as another node: change the members of one of the two"),
            Breaks::RuleNotHeld(refusal) => format!("{unit}: a rule of the new version over the node and its members does not hold ({refusal:?}): change the node or its members until it does"),
            Breaks::FactValueRepeated { attribute } => format!(
                "{unit}: it holds a value of the unique fact {attribute} that another unit of the kind holds under the new version: change one of the two values"
            ),
            Breaks::Refused(refusal) => format!("{unit}: the new version refuses it ({refusal:?}): change it until the version admits it"),
            Breaks::KindRetired { kind, at } => match Date::of_time(*at) {
                Ok(day) => format!("{unit}: the kind `{kind}` retired on {}: it is read as it stands; use a kind in force", day.text()),
                // A stored time no calendar day holds is shown as it is stored.
                Err(refusal) => format!("{unit}: the kind `{kind}` retired at {at} microseconds ({refusal:?}): it is read as it stands; use a kind in force"),
            },
        }
    }
}
