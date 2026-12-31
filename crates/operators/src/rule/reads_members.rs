//! Whether a rule reads the facts of a node's members.

use super::declared::Rule;
use super::operand::Operand;
use super::relation::Relation;

impl Operand {
    /// Whether the operand reads each member of the node by its own facts. A count reads none: it is answered by the members' kinds
    /// and states (`Headcount`).
    fn reads_members(&self) -> bool {
        match self {
            Self::Fold { .. } => true,
            Self::Check(rule) => rule.reads_members(),
            Self::Fact { .. }
            | Self::Identity(_)
            | Self::ActTime
            | Self::Constant(_)
            | Self::Span { .. }
            | Self::Bounds { .. }
            | Self::Count(_)
            | Self::Present { .. }
            | Self::Stated(_)
            | Self::ActAgent
            | Self::AgentOfEarlier { .. }
            | Self::Holding { .. } => false,
        }
    }
}

impl Rule {
    /// Whether the rule reads each member of the node by its own facts: a fold on either side, or a rule over every two members. A
    /// rule that does not is judged by the node's facts and its members' count alone.
    #[must_use]
    pub fn reads_members(&self) -> bool {
        match &self.relation {
            Relation::Pairwise => true,
            Relation::By(_operator) => self.left.reads_members() || self.right.reads_members(),
        }
    }
}
