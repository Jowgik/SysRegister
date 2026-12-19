//! Every refusal a kind gives: one variant and one code per cause (JG1200 to JG1249), and the refusals of the units below
//! passed up as they are, each with its own code.

use action::refusal::Refusal as ActionRefusal;
use base::refusal::Refusal as UnitRefusal;
use base::words::{Said, Words};
use operators::refusal::Refusal as OperatorRefusal;
use record::refusal::Refusal as RecordRefusal;
use transaction::refusal::Refusal as TransactionRefusal;

/// Why a kind refused.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refusal {
    /// The abstract unit refused.
    Unit(UnitRefusal),
    /// The record unit refused.
    Record(RecordRefusal),
    /// The action unit refused.
    Action(ActionRefusal),
    /// An operator refused: a rule a kind declares does not hold, or is not a rule an operator can judge.
    Operator(OperatorRefusal),
    /// The transaction unit refused: a reason its one rule refuses (`transaction::stated_reason`).
    Transaction(TransactionRefusal),
    /// A declared body holds a case number its class does not have, or counts that disagree with what follows; a body cut short
    /// or with more than it should is the codec's own `BodyMalformed`, passed up whole in `Unit`.
    BodyMalformed,
    /// A stored class number names no kind class.
    ClassUnknown,
    /// A stored body is of another class than the kind read.
    ClassMismatch,
    /// The versions of a kind read back are not 1, 2, 3 and so on.
    VersionGap,
    /// A kind states one attribute twice.
    AttributeRepeated,
    /// A unit states an attribute its kind does not describe.
    AttributeNotInKind,
    /// A kind marks a second business date: it marks one at most (founder-rulings.md, 2026-11-29, "C1").
    BusinessDateRepeated,
    /// Another unit of the kind already holds this value of an attribute the kind declares unique: the value is occupied.
    FactValueRepeated,
    /// A unit lacks the state fact its kind requires.
    StateMissing,
    /// A kind names a step twice.
    StepRepeated,
    /// A step starts from a state the kind does not name.
    StateUnknown,
    /// A unit starts in a state that is not its kind's first.
    StartStateWrong,
    /// A unit moves between two states no step of its kind joins.
    TransitionRefused,
    /// A kind names a measure twice.
    MeasureRepeated,
    /// An act's leg is in a measure its kind does not declare.
    MeasureNotInKind,
    /// A Membership kind declared with a pair of states whose two sides contradict: the node side requires at least 1 and the member side allows at most 0, or the reverse.
    DesignInconsistent,
    /// A node does not hold exactly the design's count of members.
    NodeSizeWrong,
    /// A member is not in exactly the design's count of nodes.
    MemberDegreeWrong,
    /// The members held are not as many as the design's.
    MemberCountWrong,
    /// A nested node pair breaks its direction: the special member is not alone beside the inner node in the outer one.
    NestingBroken,
    /// Two members of a kind with pair uniqueness are in two nodes together.
    PairRepeated,
    /// A count whose lower bound is above its upper bound.
    CountImpossible,
    /// A node membership kind has no rule for a pair of a node state and a member state: no side of any state is left to a
    /// default.
    RuleMissing,
    /// A kind gives a rule twice: a node membership kind for one pair of states, any kind the same rule over its facts.
    RuleRepeated,
    /// A rule a Membership kind declares reads the fact of a unit or of one member: it is over the node, its facts and its members.
    RuleOutsideNode,
    /// A kind names a state twice.
    StateRepeated,
    /// A node membership kind names no state on one side.
    StatesNone,
    /// A join of a member to a node the member is in.
    MemberRepeated,
    /// A leave of a member the node does not hold.
    MemberAbsent,
    /// An act names a node the held design does not hold.
    NodeUnknown,
    /// Two nodes of a kind that refuses duplicate nodes hold exactly the same members.
    NodeDuplicated,
    /// A mod is judged against a kind or version it does not modify.
    ModKindWrong,
    /// A kind no act could realize: what it describes is more than one act holds, or its parts cannot all hold together.
    Unsatisfiable,
    /// A value move on an entity that declares no measures.
    ValueNotDeclared,
    /// A stored fact of a kind carries a mark that is neither sensitive nor not sensitive.
    MarkUnknown,
    /// A stored comparison, or a table it names, is no comparison or table of the closed set a unique fact names (design.md 4.3,
    /// founder-rulings.md, 2026-11-29, "B").
    ComparisonUnknown,
    /// An operation kind names a parameter twice.
    ParameterRepeated,
    /// A step names a parameter the operation does not declare.
    ParameterUnknown,
    /// A declared parameter no step uses.
    ParameterUnused,
    /// An operation kind has no step.
    ExpansionEmpty,
    /// A step is an operation of the wall, not a unit primitive.
    StepNotAPrimitive,
    /// The grant an operation needs is the grant of no operation its expansion calls.
    GrantNotInExpansion,
    /// A call lacks an argument of a declared parameter.
    ArgumentMissing,
    /// A call gives an argument no parameter declares, or one parameter twice.
    ArgumentUnknown,
    /// A call gives an argument of another type than its parameter's.
    ArgumentTypeWrong,
    /// A transaction has no part.
    TransactionEmpty,
    /// A transaction has a part of an effect its kind does not allow.
    EffectNotAllowed,
    /// A transaction kind allows no effect.
    EffectsNone,
    /// A time guard of an operation kind that names no act time on either side.
    GuardNotTimed,
    /// A stored kind carries an access that is neither open nor closed (design.md 4.4).
    AccessUnknown,
    /// An operation kind's step names a unit that no step before it makes and no unit parameter names, a State, Retract or Leave step
    /// names a unit that is no unit parameter, or a Leave names a node no earlier step begins under that name.
    UnitUnknown,
    /// Two steps of an operation kind make a unit under one name, a step makes a unit under the name of a unit parameter, or two steps
    /// begin a node under one name.
    UnitRepeated,
    /// A path of an operation kind takes its amount from a parameter that is not of the type Amount.
    AmountNotAnAmount,
    /// A State or Retract step names no fact: it makes no primitive, so no call of the kind is ever its expansion (JG1033 at every
    /// call) and the kind is refused when it is declared.
    StepStatesNothing,
    /// A Join step states no fact: the node it begins holds no fact, so it holds no state of its node kind, every call of the kind
    /// is refused at the node's state (JG1263 at every call), and the kind is refused when it is declared.
    JoinHoldsNoState,
    /// A unit joins a node of a kind that declares its member kinds, and the unit's kind is not one of them (design.md section 3:
    /// a Membership kind declares its member kinds).
    MemberKindNotDeclared,
    /// A kind declares one link field twice (founder-rulings.md#place, 2026-12-01).
    LinkRepeated,
}

base::coded! {
    Refusal passes [Unit = 1, Record = 2, Action = 3, Operator = 4, Transaction = 5]
    BodyMalformed = "JG1200",
    ClassUnknown = "JG1201",
    ClassMismatch = "JG1202",
    VersionGap = "JG1203",
    AttributeRepeated = "JG1204",
    AttributeNotInKind = "JG1205",
    BusinessDateRepeated = "JG1455",
    FactValueRepeated = "JG1213",
    StateMissing = "JG1206",
    StepRepeated = "JG1207",
    StateUnknown = "JG1208",
    StartStateWrong = "JG1209",
    TransitionRefused = "JG1210",
    MeasureRepeated = "JG1211",
    MeasureNotInKind = "JG1212",
    DesignInconsistent = "JG1214",
    NodeSizeWrong = "JG1216",
    MemberDegreeWrong = "JG1217",
    MemberCountWrong = "JG1218",
    NestingBroken = "JG1219",
    PairRepeated = "JG1233",
    CountImpossible = "JG1240",
    RuleMissing = "JG1241",
    RuleRepeated = "JG1242",
    StateRepeated = "JG1243",
    StatesNone = "JG1244",
    MemberRepeated = "JG1245",
    MemberAbsent = "JG1246",
    NodeUnknown = "JG1247",
    NodeDuplicated = "JG1248",
    ModKindWrong = "JG1249",
    RuleOutsideNode = "JG1290",
    Unsatisfiable = "JG1235",
    ValueNotDeclared = "JG1236",
    MarkUnknown = "JG1237",
    ComparisonUnknown = "JG1350",
    ParameterRepeated = "JG1220",
    ParameterUnknown = "JG1221",
    ParameterUnused = "JG1222",
    ExpansionEmpty = "JG1223",
    StepNotAPrimitive = "JG1224",
    GrantNotInExpansion = "JG1225",
    ArgumentMissing = "JG1226",
    ArgumentUnknown = "JG1227",
    ArgumentTypeWrong = "JG1228",
    TransactionEmpty = "JG1229",
    // JG1230, a transaction with no reason, is retired: the transaction atom's ReasonBlank (transaction::stated_reason) is that refusal.
    EffectNotAllowed = "JG1231",
    EffectsNone = "JG1232",
    GuardNotTimed = "JG1238",
    AccessUnknown = "JG1268",
    UnitUnknown = "JG1281",
    UnitRepeated = "JG1282",
    AmountNotAnAmount = "JG1283",
    StepStatesNothing = "JG1286",
    JoinHoldsNoState = "JG1293",
    MemberKindNotDeclared = "JG1348",
    LinkRepeated = "JG1351",
}

impl Refusal {
    /// What the refusal says and the next step, beside its code.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::Unit(_) | Self::Record(_) | Self::Action(_) | Self::Operator(_) | Self::Transaction(_) => Said::Passed,
            Self::BodyMalformed => Said::Own(Words::new("The kind's body is cut short, has extra bytes, or has counts that do not match what follows.", "Send the kind body whole, with each list and count matching the body.")),
            Self::ClassUnknown => Said::Own(Words::new("A stored class number names no kind class.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::ClassMismatch => Said::Own(Words::new("The stored body is for another kind class than the one read.", "Send a body of the kind class named.")),
            Self::VersionGap => Said::Own(Words::new("The stored versions of a kind are not numbered 1, 2, 3 and on.", "Report it to the operator; a kind's versions come in order.")),
            Self::AttributeRepeated => Said::Own(Words::new("A kind states one attribute twice.", "List each attribute once in the kind.")),
            Self::AttributeNotInKind => Said::Own(Words::new("A unit states an attribute its kind does not describe.", "Name only attributes the kind describes.")),
            Self::BusinessDateRepeated => Said::Own(Words::new("A kind marks more than one business date.", "Mark one business date at most.")),
            Self::FactValueRepeated => Said::Own(Words::new("Another unit of this kind already holds this value of a unique attribute.", "Choose another value for the attribute.")),
            Self::StateMissing => Said::Own(Words::new("A unit lacks the state attribute its kind requires.", "State the unit's state with the attribute the kind names.")),
            Self::StepRepeated => Said::Own(Words::new("A kind names one step twice.", "Give each step its own name.")),
            Self::StateUnknown => Said::Own(Words::new("A step starts from a state the kind does not name.", "Name a state the kind declares.")),
            Self::StartStateWrong => Said::Own(Words::new("A unit starts in a state that is not its kind's first state.", "Start the unit in the kind's first state.")),
            Self::TransitionRefused => Said::Own(Words::new("A unit moves between two states that no step of its kind joins.", "Use a step the kind declares between those states.")),
            Self::MeasureRepeated => Said::Own(Words::new("A kind names one measure twice.", "List each measure once in the kind.")),
            Self::MeasureNotInKind => Said::Own(Words::new("The act moves value in a measure its kind does not declare.", "Use a measure the kind declares.")),
            Self::DesignInconsistent => Said::Own(Words::new("A membership kind declares counts over two states that can never both be met.", "Change the count rules so both sides of each state pair can hold.")),
            Self::NodeSizeWrong => Said::Own(Words::new("A node does not hold the exact number of members its kind's count requires.", "Add or remove members until the node holds the count.")),
            Self::MemberDegreeWrong => Said::Own(Words::new("A member is not in the exact number of nodes its kind's count requires.", "Join or leave nodes until the member is in the count.")),
            Self::MemberCountWrong => Said::Own(Words::new("The members held are not as many as the kind's design requires.", "Check the node's member count against the kind's count rule.")),
            Self::NestingBroken => Said::Own(Words::new("A nested pair of nodes breaks its direction: the special member must sit alone beside the inner node in the outer one.", "Nest the nodes as the kind declares.")),
            Self::PairRepeated => Said::Own(Words::new("Two members of a kind with pair uniqueness sit together in two nodes.", "Join the pair to one node only.")),
            Self::CountImpossible => Said::Own(Words::new("A count rule has a lower bound above its upper bound.", "Raise the upper bound or lower the lower bound.")),
            Self::RuleMissing => Said::Own(Words::new("A membership kind has no count rule for a node state and member state pair.", "Give a count rule for every pair of node and member states.")),
            Self::RuleRepeated => Said::Own(Words::new("A kind gives one rule twice.", "Give each rule once.")),
            Self::RuleOutsideNode => Said::Own(Words::new("A membership kind's rule reads a fact outside the node, its facts and its members.", "Write the rule over the node, its facts and its members only.")),
            Self::StateRepeated => Said::Own(Words::new("A kind names one state twice.", "List each state once in the kind.")),
            Self::StatesNone => Said::Own(Words::new("A membership kind names no state on one side.", "Name at least one node state and one member state.")),
            Self::MemberRepeated => Said::Own(Words::new("A join names a member already in the node.", "Check the node's current members before joining.")),
            Self::MemberAbsent => Said::Own(Words::new("A leave names a member the node does not hold.", "Check the node's current members before leaving.")),
            Self::NodeUnknown => Said::Own(Words::new("The act names a node the held design does not hold.", "Check the node's id and that its kind declares the node.")),
            Self::NodeDuplicated => Said::Own(Words::new("Two nodes of a kind that refuses duplicate nodes hold exactly the same members.", "Give each node a different set of members.")),
            Self::ModKindWrong => Said::Own(Words::new("A mod is judged against a kind or version it does not modify.", "Send a mod for the kind and version it names.")),
            Self::Unsatisfiable => Said::Own(Words::new("A kind could not be realized: its description is larger than one act holds, or its parts cannot all hold together.", "Split the kind or loosen its parts so one act can realize it.")),
            Self::ValueNotDeclared => Said::Own(Words::new("Value is moved on a unit whose kind declares no measures.", "Move value only on a unit whose kind declares measures.")),
            Self::MarkUnknown => Said::Own(Words::new("A stored fact of a kind carries a mark that is neither sensitive nor not sensitive.", "Report the organization and its act to the operator; the stored row was changed outside the engine.")),
            Self::ComparisonUnknown => Said::Own(Words::new("A unique attribute names a comparison the closed set does not have.", "Use exact or ignoring_case.")),
            Self::ParameterRepeated => Said::Own(Words::new("An operation kind names one parameter twice.", "Give each parameter its own name.")),
            Self::ParameterUnknown => Said::Own(Words::new("A step names a parameter the operation does not declare.", "Name a parameter the operation declares.")),
            Self::ParameterUnused => Said::Own(Words::new("An operation declares a parameter that no step uses.", "Use the parameter in a step or remove it.")),
            Self::ExpansionEmpty => Said::Own(Words::new("An operation kind has no step.", "Give the operation at least one step.")),
            Self::StepNotAPrimitive => Said::Own(Words::new("A step calls an operation of the organization instead of a unit primitive.", "Use a unit primitive: start, state, retract, join or leave.")),
            Self::GrantNotInExpansion => Said::Own(Words::new("The grant an operation needs is not the grant of any operation its steps call.", "Name as the operation's grant one its steps call for.")),
            Self::ArgumentMissing => Said::Own(Words::new("A call lacks an argument for a declared parameter.", "Send every argument the operation declares.")),
            Self::ArgumentUnknown => Said::Own(Words::new("A call gives an argument no parameter declares, or one parameter twice.", "Send only the operation's declared parameters, each once.")),
            Self::ArgumentTypeWrong => Said::Own(Words::new("A call gives an argument of another type than its parameter's.", "Send an argument of the parameter's type.")),
            Self::TransactionEmpty => Said::Own(Words::new("A transaction has no part.", "Give the transaction at least one change.")),
            Self::EffectNotAllowed => Said::Own(Words::new("A transaction has a part of an effect its kind does not allow.", "Use only effects the transaction kind allows.")),
            Self::EffectsNone => Said::Own(Words::new("A transaction kind allows no effect.", "Allow at least one effect in the transaction kind.")),
            Self::GuardNotTimed => Said::Own(Words::new("A time guard of an operation kind names no act time on either side.", "Compare against the act's time on one side of the guard.")),
            Self::AccessUnknown => Said::Own(Words::new("A stored kind carries an access that is neither open nor closed.", "Use open or closed access.")),
            Self::UnitUnknown => Said::Own(Words::new("An operation step names a unit that no earlier step makes and no unit parameter names, or leaves a unit that is not a unit parameter or node named earlier.", "Name a unit made earlier, a unit parameter, or a node an earlier step began.")),
            Self::UnitRepeated => Said::Own(Words::new("Two steps make a unit under one name, a step uses a unit parameter's name, or two steps begin a node under one name.", "Give each unit and node one name, different from the parameter names.")),
            Self::AmountNotAnAmount => Said::Own(Words::new("A path takes its amount from a parameter that is not of type Amount.", "Use an Amount parameter for the path's amount.")),
            Self::StepStatesNothing => Said::Own(Words::new("A State or Retract step names no fact.", "Name the fact the step changes.")),
            Self::JoinHoldsNoState => Said::Own(Words::new("A Join step states no fact, so the node it begins has no state.", "State the node's state in the Join step.")),
            Self::MemberKindNotDeclared => Said::Own(Words::new("A unit joins a node whose kind does not declare the unit's kind as a member.", "Join a node kind that declares the unit's kind among its member kinds.")),
            Self::LinkRepeated => Said::Own(Words::new("A kind declares one link field twice.", "Declare each link field once.")),
        }
    }
}

impl From<UnitRefusal> for Refusal {
    fn from(passed: UnitRefusal) -> Self {
        Self::Unit(passed)
    }
}

/// A record refusal passed up keeps the unit that owns its code: one the record itself passed up from the abstract unit is the
/// abstract unit's, as `Unit`, never `Record(Unit(..))`, so one cause has one form.
impl From<RecordRefusal> for Refusal {
    fn from(passed: RecordRefusal) -> Self {
        match passed {
            RecordRefusal::Unit(below) => Self::Unit(below),
            own @ (RecordRefusal::AmountOverflow
            | RecordRefusal::LineBelowOne
            | RecordRefusal::LineOverflow
            | RecordRefusal::CountOverflow
            | RecordRefusal::VersionBelowOne
            | RecordRefusal::VersionOverflow
            | RecordRefusal::VersionOfAnotherUnit
            | RecordRefusal::VersionWithoutChange
            | RecordRefusal::HoldingBelowZero
            | RecordRefusal::HoldingAboveZero
            | RecordRefusal::StartWithoutFact
            | RecordRefusal::RowForeign
            | RecordRefusal::UnitUnknown
            | RecordRefusal::UnitAlreadyStarted
            | RecordRefusal::VersionNotOfItsChain
            | RecordRefusal::UnitNotYours
            | RecordRefusal::StanceUnknown
            | RecordRefusal::PermitUnknown
            | RecordRefusal::ModHalfStored
            | RecordRefusal::FactAttributeRepeated
            | RecordRefusal::ModdingUnknown) => Self::Record(own),
        }
    }
}

impl From<ActionRefusal> for Refusal {
    fn from(passed: ActionRefusal) -> Self {
        Self::Action(passed)
    }
}

/// A transaction refusal passed up keeps the unit that owns its code: one the transaction passed up from the abstract unit or the
/// record is theirs, so one cause has one form.
impl From<TransactionRefusal> for Refusal {
    fn from(passed: TransactionRefusal) -> Self {
        match passed {
            TransactionRefusal::Unit(below) => Self::Unit(below),
            TransactionRefusal::Record(below) => Self::from(below),
            own @ (TransactionRefusal::ReasonBlank
            | TransactionRefusal::RefusedMovesValue
            | TransactionRefusal::LineOutOfOrder
            | TransactionRefusal::TriggerDisagrees
            | TransactionRefusal::LeafMismatch
            | TransactionRefusal::PathUnitUnknown
            | TransactionRefusal::ChangesNothing
            | TransactionRefusal::CauseNumberUnknown
            | TransactionRefusal::FactAttributeRepeated
            | TransactionRefusal::PathsOverCeiling
            | TransactionRefusal::FactsOverCeiling
            | TransactionRefusal::MembershipsOverCeiling
            | TransactionRefusal::StartsOverCeiling) => Self::Transaction(own),
        }
    }
}

impl From<OperatorRefusal> for Refusal {
    fn from(passed: OperatorRefusal) -> Self {
        Self::Operator(passed)
    }
}
