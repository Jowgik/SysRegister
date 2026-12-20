//! Every refusal the node unit gives: one variant and one code per cause (JG1000 to JG1049).

use record::refusal::Refusal as RecordRefusal;
use base::fact::FactType;
use base::refusal::Refusal as UnitRefusal;
use base::words::{Said, Words};

/// Why the node unit refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// The abstract unit refused: an id, a time or a leaf.
    Unit(UnitRefusal),
    /// The record unit refused: a stored fact's bytes, whose one encoding is the record unit's, or a version number.
    Record(RecordRefusal),
    /// A version states one attribute twice.
    FactAttributeRepeated,
    /// A stored fact's type number names no fact type.
    FactTagUnknown,
    /// A stored version's leaf is not the leaf of its fields, its facts and the leaf before it.
    NodeLeafMismatch,
    /// A fact row belongs to another wall, node or version than the version it is assembled under.
    FactOfAnotherNode,
    /// A version is not the one after the last version of its node.
    VersionOfAnotherNode,
    /// A version after the first states no fact.
    VersionWithoutChange,
    /// A node's first version takes a fact back.
    FactRetractedAtStart,
    /// A version's transaction is of another wall than its node.
    VersionOfAnotherWall,
    /// A transaction states one membership twice.
    ChangeRepeated,
    /// The lines of a transaction's membership changes are not 1, 2, 3 and on, each once.
    ChangeLineOutOfOrder,
    /// A line number does not fit 64 bits.
    ChangeLineOverflow,
    /// A membership change belongs to another transaction or wall than the one it is assembled under.
    ChangeOfAnotherTransaction,
    /// A stored membership change's leaf is not the leaf of its fields.
    ChangeLeafMismatch,
    /// A stored membership row names its member in no reference column, or in more than one.
    MemberColumnsNotOne,
    /// A join of a unit that is a member of that node now.
    AlreadyMember,
    /// A leave of a unit that is not a member of that node now.
    NotMember,
    /// A membership change of another wall than the roster's.
    MembershipOfAnotherWall,
    /// A membership change names a node this wall has none of.
    NodeUnknown,
    /// A membership change names a member this wall has no unit for.
    MemberUnknown,
    /// A request changes a membership at an act's node, which takes its members only from its act.
    ActNodeTakesNoRequest,
    /// The stored changes of one membership are not a join, then a leave, then a join, and on: a leave before its join, or
    /// two joins with no leave between.
    MembershipsOutOfStep,
    /// A walk would pass the bound its caller gave.
    WalkTooDeep,
    /// A count does not fit 64 bits.
    CountOverflow,
    /// The act's content is empty, or a kind's call carries a change set of its own: an act calls at least one unit operation
    /// (docs/design.md, section 4.2).
    OperationNotOne,
    /// The act's agent holds no grant for the operation the act calls (docs/design.md, 4.5).
    NotGranted,
    /// A founding act on a wall that already holds a grant node.
    FoundingOnUsedWall,
    /// A join that makes a node a member of itself, or closes a loop of nodes: nesting is acyclic (docs/design.md, section 2;
    /// founder-rulings.md#place, "A").
    NodeLoop,
    /// An act joins a member to a grant node whose grant its agent does not hold: a grant is not implied by another
    /// (docs/design.md, 4.5), so no act gives a grant its agent does not hold.
    GrantGivenNotHeld,
    /// An act creates a grant wider than the grants its agent holds: a write grant for an operation the agent does not hold,
    /// or a read grant for an attribute or a reach its own read grants do not cover (founder-rulings.md, the 2026-11-29 line,
    /// his "yes to three" to "May an act create a grant after founding, and who may call it").
    GrantCreatedNotHeld,
    /// A request begins a node under an id its wall holds already, a node's, an act node's or a unit's, or under the id of
    /// another node it begins: a node begun takes a new id (founder-rulings.md#transaction, rule 1; design.md section 3).
    NodeIdHeld,
    /// A request begins a node under an id other than the one its wall, its transaction and its position among the nodes the
    /// request begins give (`Beginning::by`): an id the caller chose, another wall's node id or a unit's (design.md section 3;
    /// core-rules.md bar 8, isolation).
    NodeIdNotIssued,
    /// An act of an agent changes the members or the facts of a node that another agent owns (the individual wall,
    /// docs/design/individual-wall.md): inside one wall a node is changed only by its owner.
    NodeNotYours,
    /// A number names no atom.
    AtomUnknown,
    /// A stored step number names no step.
    StepUnknown,
    /// A stored ask case number names no case of an ask.
    AskUnknown,
    /// A stored decision number names no decision.
    DecisionUnknown,
    /// A stored node begun holds no member: a node is begun by its first member.
    BeginningWithoutMember,
}

base::coded! {
    Refusal passes [Unit = 1, Record = 2]
    FactAttributeRepeated = "JG1000",
    FactTagUnknown = "JG1001",
    NodeLeafMismatch = "JG1003",
    FactOfAnotherNode = "JG1004",
    VersionOfAnotherNode = "JG1005",
    // JG1006, a version dated before its node's last, is retired: the time unit's ClockWentBack is that refusal.
    VersionWithoutChange = "JG1007",
    FactRetractedAtStart = "JG1008",
    VersionOfAnotherWall = "JG1009",
    ChangeRepeated = "JG1010",
    ChangeLineOutOfOrder = "JG1011",
    ChangeLineOverflow = "JG1012",
    ChangeOfAnotherTransaction = "JG1013",
    ChangeLeafMismatch = "JG1014",
    MemberColumnsNotOne = "JG1034",
    AlreadyMember = "JG1020",
    NotMember = "JG1021",
    MembershipOfAnotherWall = "JG1022",
    NodeUnknown = "JG1023",
    MemberUnknown = "JG1024",
    ActNodeTakesNoRequest = "JG1025",
    MembershipsOutOfStep = "JG1026",
    WalkTooDeep = "JG1030",
    CountOverflow = "JG1031",
    OperationNotOne = "JG1033",
    NotGranted = "JG1032",
    FoundingOnUsedWall = "JG1035",
    NodeLoop = "JG1036",
    GrantGivenNotHeld = "JG1037",
    // JG1041 is the probe's proposal for this refusal, but the base holds AtomUnknown at JG1041, and a fault code is never
    // reused; GrantCreatedNotHeld takes the next free code, JG1046.
    GrantCreatedNotHeld = "JG1046",
    NodeIdHeld = "JG1038",
    NodeIdNotIssued = "JG1039",
    NodeNotYours = "JG1040",
    AtomUnknown = "JG1041",
    StepUnknown = "JG1042",
    AskUnknown = "JG1043",
    DecisionUnknown = "JG1044",
    BeginningWithoutMember = "JG1045",
}

impl Refusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Unit(_) | Self::Record(_) => Said::Passed,
            Self::FactAttributeRepeated => Said::Own(Words::new("A version states one attribute twice.", "State each attribute once in a version.")),
            Self::FactTagUnknown => Said::Own(Words::new("A stored fact's type number names no fact type.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::NodeLeafMismatch => Said::Own(Words::new("A stored node version does not match its fields, facts and previous version.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::FactOfAnotherNode => Said::Own(Words::new("A fact row belongs to another organization, node or version than the one it is read under.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::VersionOfAnotherNode => Said::Own(Words::new("A version is not the next one after the node's last version.", "Start a new version from the node's latest version.")),
            Self::VersionWithoutChange => Said::Own(Words::new("A version after the first states no fact.", "State at least one fact change in each new version.")),
            Self::FactRetractedAtStart => Said::Own(Words::new("A node's first version takes a fact back.", "Start the node with facts set; retract a fact only in a later version.")),
            Self::VersionOfAnotherWall => Said::Own(Words::new("A version's transaction belongs to another organization.", "Send the change in an act of the organization that holds the node.")),
            Self::ChangeRepeated => Said::Own(Words::new("A transaction states one membership change twice.", "List each membership change once.")),
            Self::ChangeLineOutOfOrder => Said::Own(Words::new("A transaction's membership lines are not numbered 1, 2, 3 and on, each once.", "Number the membership lines in order from 1.")),
            Self::ChangeLineOverflow => Said::Own(Words::new("A membership line number does not fit 64 bits.", "Use fewer membership lines.")),
            Self::ChangeOfAnotherTransaction => Said::Own(Words::new("A membership change belongs to another transaction or organization.", "Send each change in its own transaction and organization.")),
            Self::ChangeLeafMismatch => Said::Own(Words::new("A stored membership change does not match its fields.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::MemberColumnsNotOne => Said::Own(Words::new("A stored membership row names its member in no column or in more than one.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::AlreadyMember => Said::Own(Words::new("The unit is already a member of that node.", "Choose a node the unit is not in, or do not join it again.")),
            Self::NotMember => Said::Own(Words::new("The unit is not a member of that node.", "Check the node and unit, or join the unit before leaving it.")),
            Self::MembershipOfAnotherWall => Said::Own(Words::new("A membership change is for another organization than the roster's.", "Send the change in an act of the organization that holds the node and member.")),
            Self::NodeUnknown => Said::Own(Words::new("This organization holds no node of this id.", "Check the node's id, which the act that began it named.")),
            Self::MemberUnknown => Said::Own(Words::new("This organization holds no unit of this member's id.", "Check the member's id, which the act that started it named.")),
            Self::ActNodeTakesNoRequest => Said::Own(Words::new("A request changes the membership of an act's node.", "Change an act's members only through the act itself.")),
            Self::MembershipsOutOfStep => Said::Own(Words::new("The stored changes of one membership are not a join, a leave, a join and on.", "Report the organization and its act to the operator; the stored changes were changed outside the engine.")),
            Self::WalkTooDeep => Said::Own(Words::new("Walking the node graph would pass the depth limit.", "Ask for a smaller part of the graph, or check for a loop.")),
            Self::CountOverflow => Said::Own(Words::new("A count does not fit 64 bits.", "Use fewer members.")),
            Self::OperationNotOne => Said::Own(Words::new("The act calls no unit operation, or a kind's call carries a change set of its own.", "Send an act that calls at least one unit operation; a kind's call carries its arguments only.")),
            Self::NotGranted => Said::Own(Words::new("The agent holds no grant for this operation.", "Ask an agent that holds the grant to perform the operation, or add the grant.")),
            Self::FoundingOnUsedWall => Said::Own(Words::new("The organization already holds grants, so it cannot be founded again.", "Use the existing organization, or create a new one.")),
            Self::NodeLoop => Said::Own(Words::new("The join would make a node a member of itself or close a loop of nodes.", "Join the node to a node that is not inside it.")),
            Self::GrantGivenNotHeld => Said::Own(Words::new("The act joins an agent to a grant node for a grant its agent does not hold.", "Give only grants the acting agent holds, or use an agent that holds the grant.")),
            Self::GrantCreatedNotHeld => Said::Own(Words::new("The act creates a grant wider than the grants its agent holds.", "Create only grants the acting agent holds, or use an agent that holds them.")),
            Self::NodeIdHeld => Said::Own(Words::new("This organization already holds a unit or node of this id, or another node in this act has it.", "Choose a new id the organization does not hold.")),
            Self::NodeIdNotIssued => Said::Own(Words::new("The node id is not the one the organization, act and node position assign.", "Let the record assign the node's id, or send the exact id its place gives.")),
            Self::NodeNotYours => Said::Own(Words::new("The node belongs to another agent, and an act of one agent changes only its own nodes.", "Use the node's owner agent, or ask the owner to make the change.")),
            Self::AtomUnknown => Said::Own(Words::new("A stored number names no atom.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::StepUnknown => Said::Own(Words::new("A stored step number names no step.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::AskUnknown => Said::Own(Words::new("A stored ask case number names no case.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::DecisionUnknown => Said::Own(Words::new("A stored decision number names no decision.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::BeginningWithoutMember => Said::Own(Words::new("A stored node was begun with no member.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
        }
    }
}

impl Refusal {
    /// The fact type a stored type number names, by the node's own table: a number no fact type has is the node's
    /// `FactTagUnknown`, so a row reader asks the node and never the abstract unit's `FactTypeUnknown`.
    ///
    /// # Errors
    /// `FactTagUnknown` when no fact type has the number.
    pub fn fact_tag(number: i64) -> Result<FactType, Self> {
        FactType::from_number(number).map_err(|_unknown| Self::FactTagUnknown)
    }
}

impl From<RecordRefusal> for Refusal {
    fn from(passed: RecordRefusal) -> Self {
        Self::Record(passed)
    }
}

impl From<UnitRefusal> for Refusal {
    fn from(passed: UnitRefusal) -> Self {
        Self::Unit(passed)
    }
}

impl From<base::fact::Repeated> for Refusal {
    fn from(repeated: base::fact::Repeated) -> Self {
        match repeated {
            base::fact::Repeated::Attribute => Self::FactAttributeRepeated,
        }
    }
}
