//! Every refusal the action unit gives: one variant and one code per cause (JG1100 to JG1149), and the refusals of the
//! units below passed up as they are, each with its own code.

use ::node::refusal::Refusal as NodeRefusal;
use record::refusal::Refusal as RecordRefusal;
use transaction::refusal::Refusal as TransactionRefusal;
use trigger::refusal::Refusal as TriggerRefusal;
use base::refusal::Refusal as UnitRefusal;
use base::words::{Said, Words};

/// Why the action unit refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// The abstract unit refused.
    Unit(UnitRefusal),
    /// The node unit refused.
    Node(NodeRefusal),
    /// The transaction unit refused.
    Transaction(TransactionRefusal),
    /// The trigger unit refused the trigger its act makes.
    Trigger(TriggerRefusal),
    /// The record unit refused a stored value or a count.
    Record(RecordRefusal),
    /// A stored action's leaf is not the leaf of its fields.
    ActionLeafMismatch,
    /// A refused act carries value, or reaches a unit: it moves nothing.
    RefusedActReaches,
    /// A stored operation number names no operation.
    OperationUnknown,
    /// An operation number a caller sent names no operation.
    SentOperationUnknown,
    /// A stored level number names no level.
    LevelUnknown,
    /// An applied act has no grant decision: no act is exempt from the grant for its operation.
    AppliedWithoutGrant,
    /// A version handed to the act belongs to another wall than the act's.
    VersionOfAnotherWall,
    /// A version handed to the act was made by another transaction than the act's.
    VersionOfAnotherTransaction,
    /// An action states two facts of one attribute: an action holds one value per attribute.
    FactAttributeRepeated,
    /// A stored act node names both an operation it called and a refused call of a kind, or both one operation and a mixed list:
    /// an act calls one way or the other.
    CalledTwoWays,
    /// A stored act node's operation list is not two or more known operations in ascending order.
    CalledOperationsMalformed,
    /// A stored act node's grant list is empty, repeats a grant, or stands beside a single grant.
    UsedMalformed,
}

// JG1107, JG1108 and JG1109 were the refusals of an action's later versions, which have no case (an action is written once),
// and are retired; JG1100, JG1101, JG1104, JG1105 and JG1106 were the refusals of a second round, which no act has
// (docs/design.md, section 4.2), and are retired.
base::coded! {
    Refusal passes [Unit = 1, Node = 2, Transaction = 3, Trigger = 4, Record = 5]
    ActionLeafMismatch = base::Code::ActionLeafMismatch,
    RefusedActReaches = base::Code::RefusedActReaches,
    OperationUnknown = base::Code::OperationUnknown,
    SentOperationUnknown = base::Code::SentOperationUnknown,
    LevelUnknown = base::Code::LevelUnknown,
    AppliedWithoutGrant = base::Code::AppliedWithoutGrant,
    FactAttributeRepeated = base::Code::ActionFactAttributeRepeated,
    VersionOfAnotherWall = base::Code::ActionVersionOfAnotherWall,
    VersionOfAnotherTransaction = base::Code::VersionOfAnotherTransaction,
    // JG1113, the act's transaction naming another trigger, is retired: the transaction unit's TriggerDisagrees is that refusal.
    CalledTwoWays = base::Code::CalledTwoWays,
    CalledOperationsMalformed = base::Code::CalledOperationsMalformed,
    UsedMalformed = base::Code::UsedMalformed,
}

impl Refusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Unit(passed) => passed.words(),
            Self::Node(passed) => passed.words(),
            Self::Transaction(passed) => passed.words(),
            Self::Trigger(passed) => passed.words(),
            Self::Record(passed) => passed.words(),
            Self::ActionLeafMismatch => Said::Own(Words::new("A stored action does not match its fields and facts.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::RefusedActReaches => Said::Own(Words::new("A refused act carries value or reaches a unit; a refused act changes nothing.", "Send a valid act; a refused act moves nothing.")),
            Self::OperationUnknown => Said::Own(Words::new("A stored operation number names no operation.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::SentOperationUnknown => Said::Own(Words::new("An operation number sent names no operation.", "Send the number of an operation, 1 (start) to 14 (erase).")),
            Self::LevelUnknown => Said::Own(Words::new("A stored level number names no level.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::AppliedWithoutGrant => Said::Own(Words::new("An applied act has no grant decision.", "Report the organization and its act to the operator; every act needs the grant for its operation.")),
            Self::FactAttributeRepeated => Said::Own(Words::new("An action states two facts of one attribute.", "State one value per attribute in an action.")),
            Self::VersionOfAnotherWall => Said::Own(Words::new("A version handed to the act belongs to another organization.", "Send the version of the act's own organization.")),
            Self::VersionOfAnotherTransaction => Said::Own(Words::new("A version handed to the act was made by another transaction.", "Send the version made by this act's own transaction.")),
            Self::CalledTwoWays => Said::Own(Words::new("A stored act names both an operation it called and a refused call of a kind, or both one operation and a mixed list; an act calls one way or the other.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::CalledOperationsMalformed => Said::Own(Words::new("A stored act's operation list is not two or more operations in ascending order.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::UsedMalformed => Said::Own(Words::new("A stored act's grant list is empty, repeats a grant, or stands beside a single grant.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
        }
    }
}

impl From<UnitRefusal> for Refusal {
    fn from(passed: UnitRefusal) -> Self {
        Self::Unit(passed)
    }
}

impl From<NodeRefusal> for Refusal {
    fn from(passed: NodeRefusal) -> Self {
        Self::Node(passed)
    }
}

impl From<TransactionRefusal> for Refusal {
    fn from(passed: TransactionRefusal) -> Self {
        Self::Transaction(passed)
    }
}

impl From<TriggerRefusal> for Refusal {
    fn from(passed: TriggerRefusal) -> Self {
        Self::Trigger(passed)
    }
}

impl From<RecordRefusal> for Refusal {
    fn from(passed: RecordRefusal) -> Self {
        Self::Record(passed)
    }
}

impl From<base::fact::Repeated> for Refusal {
    fn from(repeated: base::fact::Repeated) -> Self {
        match repeated {
            base::fact::Repeated::Attribute => Self::FactAttributeRepeated,
        }
    }
}
