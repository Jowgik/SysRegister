//! The rules a kind holds an act to, one variant and one code each (JG1250 to JG1299), as the cause an act is refused with.
//! JG1252 (`NodeCountsNotExact`) is retired and never reused: a node count is refused by the membership kind's own refusal.

use crate::words::{Said, Words};

/// Why the judge refused an act or a declaration of a kind version.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    /// A unit moves from one state to another by a step its kind does not name.
    StateStepNotAllowed,
    /// The legs of an act on the units of a value record kind are in a measure the kind does not declare, or do not sum to
    /// zero in a measure.
    LegsNotBalanced,
    /// A unit or a node is pinned to a kind the wall has not declared, to a version above the one in force, or to a kind of a
    /// class its use does not fit.
    UnitOfNoKindInForce,
    /// A unit is started in a wall that has declared kinds, and states no kind (founder, 2026-11-17: "every unit must have a
    /// kind").
    UnitWithoutKind,
    /// A wall's carried kind versions (a project's declares, a wall's move) hold a trigger kind. No longer raised: a trigger kind is
    /// carried as every other class is (founder, 2026-12-15: "Trigger: A"; design.md 4.7). The old declaring door is retired too
    /// (founder, 2026-12-17: "I don't see any reason to keep old door"), refused with its own code (`timed::refusal::Refusal::DeclaringDoorRetired`,
    /// JG1451); this code is retired and never reused, and the variant stays until the programs that name every cause drop it.
    TriggerKindCarried,
    /// A declaration names a version the wall has declared already.
    VersionRepeated,
    /// A declaration names a version that is not the one after the one in force.
    VersionNotNext,
    /// A declaration gives a kind another class than the one it was declared with.
    ClassChanged,
    /// A kind version a sealed act carries has a value missing or of the wrong type among its six facts (`Carried::stored`). A body that
    /// does not read, or a class no kind has, is the kind unit's own refusal, passed up whole in `Unit`.
    BodyMalformed,
    /// A wall's move to a kind version is refused because a unit of the wall breaks that version (founder-rulings.md, 2026-11-17:
    /// "refuse a new version while any node breaks it").
    MoveBreaksUnit,
    /// A node of a membership kind, or one of its members, states no state its kind can read: the node's state attribute is not
    /// stated, a member is pinned to no kind, or its kind has no state (design.md section 3: "a realized node has a state"); or a
    /// unit or a node states its state in a value that is no text, which names no state (`act_plan::text_of`).
    NodeStateUnreadable,
    /// Made by no path: a rule the membership kind declares over a node and its members that does not hold, or cannot be read, is
    /// refused with the membership unit's own refusal, whole, in `Unit` (`WallKinds` judging `Subject::Nodes`). The variant stays
    /// until the programs that name every cause drop it.
    NodeRuleNotHeld,
    /// A call names an operation kind the wall does not hold: no kind of that name, or a kind of another class than Operation
    /// (design.md 4.2: the wall writer expands the operation "from the declaration version it holds").
    OperationNotHeld,
    /// A call names a version of an operation kind other than the one in force on the wall: a call is expanded only from the exact
    /// version it names, and only the one the wall holds.
    OperationVersionNotInForce,
    /// A call's arguments do not meet the parameters of the operation kind the wall holds.
    OperationArgumentsWrong,
    /// A call hands in, for a unit parameter, the id of a unit the wall does not hold: no start row of this wall has that id (a unit of
    /// another wall is such a unit; founder, 2026-11-19, atoms-and-units). Its code is JG1279: JG1273 and JG1274 are retired job codes.
    UnitArgumentUnknown,
    /// A call hands in, for a unit parameter, a unit of another kind than the parameter declares: the kind its start row holds
    /// (`Start::under`) is not the declared one.
    UnitArgumentWrongKind,
    /// A start names, for a link of its kind, a unit the wall does not hold: no start row of this wall has that id and the act starts no
    /// such unit (founder-rulings.md#place, 2026-12-01, his "yes" to point 5).
    LinkTargetUnknown,
    /// A start names, for a link of its kind, a unit of another kind than the link declares: the kind its start row holds, or the kind
    /// the act starts it under, is not the declared one (founder-rulings.md#place, 2026-12-01, his "yes" to point 5).
    LinkTargetWrongKind,
    /// A primitive act (start, state, retract, join or leave) changes a unit of a closed kind, or a node of a closed membership kind or
    /// one of its members, and no call of an operation expands to it (design.md 4.4: "a closed block refuses a direct call"; brief.md,
    /// promise 2). Retired, never reused: JG1265 and JG1266.
    ClosedKindCalledDirect,
    /// A unit the act starts or changes breaks a check its kind owns: a start state other than the kind's first, a fact the kind does
    /// not describe, a rule the kind declares, or a time guard of the operation called. The kind's own refusal, with its own code.
    Unit(unit::refusal::Refusal),
    /// A node the call begins is refused by the node unit's own rule: its refusal, whole, with its own code.
    Node(node::refusal::Refusal),
    /// An act a trigger kind started is refused by the kind's own rule of a firing (`timed::refusal::Refusal`): a unit lacks a fact the kind's
    /// call names, JG1414. The kind's own refusal, with its own code.
    Firing(crate::timed::refusal::Refusal),
    /// A wall's move names a project and carries no declaring act of it (founder, 2026-11-20, "build b": the move holds the project's
    /// sealed act whole, so the wall verifies alone). JG1291.
    DeclaringActAbsent,
    /// The act a move carries as the project's declaration is not the declaration of the version the move carries: it is of another wall
    /// than the project the move names or than the block that sealed it, it is not a declaring act, or it declares another name, version,
    /// class or body, or the project the move names is not the project of the wall: the one its first carried version named, so a wall
    /// takes the kinds of its own project only. JG1294.
    DeclaringActNotTheVersion,
    /// The block a move carries with the declaring act has a head that is not the head of its own fields. JG1295.
    DeclaringBlockHeadNotItsFields,
    /// The seal refuses what a move carries of the declaring act: the sealer's signature of the block's head, the proof of the act's leaf in the
    /// block, or the block's own fields. The seal's own refusal, with its own code.
    Seal(seal::refusal::Refusal),
    /// The action a move carries as the declaring act is not whole: its leaf is not the leaf of its fields and facts. The action unit's
    /// own refusal, with its own code.
    Action(action::refusal::Refusal),
}

base::coded! {
    Rule passes [Unit = 1, Node = 2, Firing = 3, Seal = 4, Action = 5]
    StateStepNotAllowed = base::Code::StateStepNotAllowed,
    LegsNotBalanced = base::Code::LegsNotBalanced,
    UnitOfNoKindInForce = base::Code::UnitOfNoKindInForce,
    VersionRepeated = base::Code::VersionRepeated,
    VersionNotNext = base::Code::VersionNotNext,
    ClassChanged = base::Code::ClassChanged,
    BodyMalformed = base::Code::KindBodyMalformed,
    UnitWithoutKind = base::Code::UnitWithoutKind,
    MoveBreaksUnit = base::Code::MoveBreaksUnit,
    NodeStateUnreadable = base::Code::NodeStateUnreadable,
    NodeRuleNotHeld = base::Code::NodeRuleNotHeld,
    OperationNotHeld = base::Code::OperationNotHeld,
    OperationArgumentsWrong = base::Code::OperationArgumentsWrong,
    UnitArgumentUnknown = base::Code::UnitArgumentUnknown,
    UnitArgumentWrongKind = base::Code::UnitArgumentWrongKind,
    LinkTargetUnknown = base::Code::KindLinkTargetUnknown,
    LinkTargetWrongKind = base::Code::LinkTargetWrongKind,
    OperationVersionNotInForce = base::Code::OperationVersionNotInForce,
    ClosedKindCalledDirect = base::Code::ClosedKindCalledDirect,
    DeclaringActAbsent = base::Code::DeclaringActAbsent,
    DeclaringActNotTheVersion = base::Code::DeclaringActNotTheVersion,
    DeclaringBlockHeadNotItsFields = base::Code::DeclaringBlockHeadNotItsFields,
    TriggerKindCarried = base::Code::TriggerKindCarried,
}

impl Rule {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Unit(passed) => passed.words(),
            Self::Node(passed) => passed.words(),
            Self::Firing(passed) => passed.words(),
            Self::Seal(passed) => passed.words(),
            Self::Action(passed) => passed.words(),
            Self::StateStepNotAllowed => Said::Own(Words::new("A unit moves between two states by a step its kind does not name.", "Use a step the kind declares between those states.")),
            Self::LegsNotBalanced => Said::Own(Words::new("The value changes of an act are in a measure the kind does not declare, or do not sum to zero in a measure.", "Use only declared measures and make each measure sum to zero.")),
            Self::UnitOfNoKindInForce => Said::Own(Words::new("A unit or node is pinned to a kind the organization has not declared, a version above the one in force, or a kind of another class.", "Use the kind version in force for the unit or node.")),
            Self::UnitWithoutKind => Said::Own(Words::new("A unit starts in an organization that declares kinds but states no kind.", "State the unit's kind when it starts.")),
            Self::TriggerKindCarried => Said::Own(Words::new("A carried kind version of a trigger kind was refused; trigger kinds are now carried as every kind is, and this code is no longer raised.", "Declare the trigger kind in the project's definitions and move each wall to it, as every kind is deployed.")),
            Self::VersionRepeated => Said::Own(Words::new("A declaration names a version the organization has already declared.", "Declare the next version after the one in force.")),
            Self::VersionNotNext => Said::Own(Words::new("A declaration names a version that is not the one after the version in force.", "Use the version after the one in force.")),
            Self::ClassChanged => Said::Own(Words::new("A declaration gives a kind another class than the one it was declared with.", "Keep the kind's class as it was declared.")),
            Self::BodyMalformed => Said::Own(Words::new("A kind version has a value missing or of the wrong type among its fields.", "Send the kind version with every field present and of the right type.")),
            Self::MoveBreaksUnit => Said::Own(Words::new("A move to a kind version is refused because a unit of the organization breaks that version.", "Change the unit or the version so every unit holds it, then move again.")),
            Self::NodeStateUnreadable => Said::Own(Words::new("A node or one of its members states no state its kind can read.", "State the node's state as text in the attribute the kind names.")),
            Self::NodeRuleNotHeld => Said::Own(Words::new("A rule the membership kind declares over the node and its members does not hold or cannot be read.", "Check the node, its facts and its members against the rule.")),
            Self::OperationNotHeld => Said::Own(Words::new("A call names an operation kind the organization does not hold.", "Declare the operation kind first, or check its name and class.")),
            Self::OperationVersionNotInForce => Said::Own(Words::new("A call names a version of an operation kind other than the one in force.", "Call the version of the operation kind in force.")),
            Self::OperationArgumentsWrong => Said::Own(Words::new("A call's arguments do not meet the parameters of the operation kind.", "Send arguments that match the operation's parameters and types.")),
            Self::UnitArgumentUnknown => Said::Own(Words::new("A call hands in the id of a unit the organization does not hold.", "Start the unit in this organization, or check its id.")),
            Self::UnitArgumentWrongKind => Said::Own(Words::new("A call hands in a unit of another kind than the parameter declares.", "Hand in a unit of the kind the parameter declares.")),
            Self::LinkTargetUnknown => Said::Own(Words::new("A start names, for a link, a unit the organization does not hold.", "Start the linked unit in this organization, or check its id.")),
            Self::LinkTargetWrongKind => Said::Own(Words::new("A start names, for a link, a unit of another kind than the link declares.", "Name a unit of the kind the link declares.")),
            Self::ClosedKindCalledDirect => Said::Own(Words::new("A direct unit operation changes a unit or node of a closed kind outside a call of its operation.", "Change the unit or node through the operation its kind declares.")),
            Self::DeclaringActAbsent => Said::Own(Words::new("A move names a project and carries no declaring act of it.", "Send the move with the project's sealed declaring act.")),
            Self::DeclaringActNotTheVersion => Said::Own(Words::new("The declaring act a move carries is not the declaration of the version it carries, or is of another organization.", "Send the project's declaring act for that exact kind version.")),
            Self::DeclaringBlockHeadNotItsFields => Said::Own(Words::new("The block a move carries with the declaring act has a head that does not match its fields.", "Send the block again exactly as sealed.")),
        }
    }
}

impl From<base::refusal::Refusal> for Rule {
    fn from(refusal: base::refusal::Refusal) -> Self {
        Self::Unit(unit::refusal::Refusal::Unit(refusal))
    }
}

/// The operators' refusal as the kind unit passes it up: a count of a node's members past the range of its integer, or below zero.
impl From<operators::refusal::Refusal> for Rule {
    fn from(refusal: operators::refusal::Refusal) -> Self {
        Self::Unit(unit::refusal::Refusal::Operator(refusal))
    }
}

impl From<record::refusal::Refusal> for Rule {
    fn from(refusal: record::refusal::Refusal) -> Self {
        Self::Unit(unit::refusal::Refusal::Record(refusal))
    }
}

impl From<node::refusal::Refusal> for Rule {
    fn from(refusal: node::refusal::Refusal) -> Self {
        Self::Node(refusal)
    }
}
