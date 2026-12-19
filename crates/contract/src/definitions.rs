//! The definitions file (ADR 0005 section 5; founder, 2026-11-27: "put an agent and build it. portal will need it."): one JSON text per
//! project that holds its kinds by name, each with its atom, its access, its state and first state, its steps and its facts by name
//! with their type, limits, whether a start must state them and whether they are personal data. `Definitions::parse` reads the text
//! once into typed values, every alternative an enum matched with no catch-all arm; `Definitions::compile` makes of them what the
//! engine's kind bodies and fact declarations take, the fact names turned to attribute ids by the project's one naming (`names`).
//! Every refusal is a `Refused`: a `Fault` with its own code, the line of the text it is on and the field it names.
//!
//! Built here: the entity and the agent atom, whose bodies hold facts, a state and its steps, and the transaction atom, whose body holds
//! its effects; an entity kind may also write the value its units hold, its sides and its measures, a currency being a measure
//! (`transaction_def`). Also built here: the membership atom (`membership_def`), the operation atom (`operation_def`) and the trigger
//! atom (`trigger_def`), each by its own door, so no atom is refused by name.
//!
//! This file is the index, and holds the list of faults with their codes and words (`Fault`), which scripts/docs/facts.py reads here.

pub mod access_word;
mod agent_body;
pub mod atom_word;
pub mod compiled;
mod compiling;
pub mod declared;
mod deploy_order;
mod entity_body;
pub mod fact_file;
pub mod kind_file;
pub mod limits_file;
pub mod lining;
pub mod link_def;
mod membership_body;
mod operations;
mod parsing;
mod reader_error;
pub mod refused;
pub mod rule_def;
mod stating_limits;
pub mod transaction_def;
pub mod whole_file;

pub use access_word::AccessWord;
pub use atom_word::AtomWord;
pub use compiled::Compiled;
pub use declared::Declared;
pub use fact_file::FactFile;
pub use kind_file::{KindFile, StepFile};
pub use limits_file::{ChoicesWord, ClassWord, LimitsFile};
pub use lining::Occurrence;
pub use refused::Refused;
pub use whole_file::Definitions;

use engine::declaration::refusal::FactRefusal;
use unit::refusal::Refusal as KindRefusal;

/// What went wrong in the definitions, each cause its own case with its own code (JG1540 to JG1559, JG1590 for a trigger's call
/// whose operation no version of is declared or held, and JG1591 to JG1592 for a kind's rules).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// The text is not JSON: it ends early or breaks the syntax.
    NotJson,
    /// The text is JSON but not the file's shape: a field is missing, unknown or of another type, or a word is not one the field takes.
    ShapeWrong,
    /// The file declares no kind.
    KindsEmpty,
    /// Two kinds carry one name.
    KindRepeated,
    /// A kind names one fact twice.
    FactRepeated,
    /// A fact's name is not 1 to 64 characters of lowercase letters, digits and underscores, the first a letter.
    FactNameMalformed,
    /// A kind's state names a fact the kind does not list.
    StateFactMissing,
    /// A kind's state fact is not of type text.
    StateFactNotText,
    /// Two kinds name one fact with different limits or a different need.
    FactConflict,
    /// The atom is one the file does not build. No longer raised: the file builds and the deploy moves a wall to every atom's kinds,
    /// the trigger's included (founder, 2026-12-15: "Trigger: A"); the code is kept and never reused.
    AtomNotBuilt,
    /// The project declares no fact of this name.
    FactNameUnknown,
    /// A wall already declares a fact of this name with other limits or another need: a declaration is never changed.
    FactLimitsChanged,
    /// The kind unit refused the kind's body: its own refusal, passed whole.
    Kind(KindRefusal),
    /// A measure's name is not 1 to 64 characters of capital letters, digits and underscores, the first a letter.
    MeasureNameMalformed,
    /// A fact's unique comparison is not one of the closed set, `exact` or `ignoring_case`.
    ComparisonUnknown,
    /// A link's field is also the name of a fact of its kind (founder-rulings.md#place, 2026-12-01).
    LinkFieldIsFact,
    /// A link's target kind is no entity or agent kind of the file.
    LinkTargetUnknown,
    /// A link's node kind is no membership kind of the file.
    LinkNodeKindUnknown,
    /// A link's node kind does not name both the kind and its target among its member kinds.
    LinkNodeKindMembers,
    /// A link's state is no node state of its node kind.
    LinkNodeStateUnknown,
    /// Two links of one kind name one target kind and one node kind, so the node a start begins could not name its field.
    LinkAmbiguous,
    /// The declaration unit refused a fact's limits: its own refusal, passed whole.
    Fact(FactRefusal),
    /// The abstract unit refused a name or an id: its own refusal, passed whole.
    Unit(base::refusal::Refusal),
    /// A trigger's call names an Operation kind no version of is declared or held: the deploy has nothing to pin the call to
    /// (`trigger_def::Trouble::OperationNotPinned`), refused before any kind is built.
    OperationNotPinned,
    /// A kind's rule names a fact the kind does not list (`rule_def`).
    RuleFactUnknown,
    /// A rule's span names two facts that are not both times or both amounts (`rule_def`).
    RuleSpanTypes,
}

base::coded! {
    Fault passes [Kind = 1, Fact = 2, Unit = 3]
    NotJson = "JG1540",
    ShapeWrong = "JG1541",
    KindsEmpty = "JG1542",
    KindRepeated = "JG1543",
    FactRepeated = "JG1544",
    FactNameMalformed = "JG1545",
    StateFactMissing = "JG1546",
    StateFactNotText = "JG1547",
    FactConflict = "JG1548",
    AtomNotBuilt = "JG1549",
    FactNameUnknown = "JG1550",
    FactLimitsChanged = "JG1551",
    MeasureNameMalformed = "JG1557",
    OperationNotPinned = "JG1590",
    ComparisonUnknown = "JG1558",
    LinkFieldIsFact = "JG1552",
    LinkTargetUnknown = "JG1553",
    LinkNodeKindUnknown = "JG1554",
    LinkNodeKindMembers = "JG1555",
    LinkNodeStateUnknown = "JG1556",
    LinkAmbiguous = "JG1559",
    RuleFactUnknown = "JG1591",
    RuleSpanTypes = "JG1592",
}

impl Fault {
    /// What the fault says and the next step, in words a developer reads; a refusal of a unit below shows that unit's code.
    #[must_use]
    pub const fn says(&self) -> (&'static str, &'static str) {
        match self {
            Self::NotJson => ("The definitions text is not JSON: it ends early or breaks the syntax.", "Fix the JSON at the line named."),
            Self::ShapeWrong => ("The definitions text is not the file's shape: a field is missing, unknown or of another type.", "Write every field the file takes, each once, and no other."),
            Self::KindsEmpty => ("The file declares no kind.", "Declare at least one kind under kinds."),
            Self::KindRepeated => ("Two kinds carry one name.", "Give each kind its own name."),
            Self::FactRepeated => ("A kind names one fact twice.", "List each fact of a kind once."),
            Self::FactNameMalformed => ("A fact's name is not 1 to 64 characters of lowercase letters, digits and underscores, the first a letter.", "Name the fact in lowercase with underscores, for example unit_price."),
            Self::StateFactMissing => ("A kind's state names a fact the kind does not list.", "List the state's fact among the kind's facts, with type text."),
            Self::StateFactNotText => ("A kind's state fact is not of type text.", "Give the state's fact the type text."),
            Self::FactConflict => ("Two kinds name one fact with different limits or a different need.", "Give the fact the same limits in every kind that names it, or name them differently."),
            Self::AtomNotBuilt => ("The atom is one the file does not build.", "Use one of the atoms the file builds: entity, agent, transaction, membership, operation or trigger."),
            Self::FactNameUnknown => ("The project declares no fact of this name.", "Check the name; the kind's facts are listed at GET /v1/walls/{wall}/kinds."),
            Self::FactLimitsChanged => ("A wall already declares a fact of this name with other limits or another need, and a declaration is never changed.", "Keep the fact's limits as they were, or name the changed fact differently."),
            Self::MeasureNameMalformed => ("A measure's name is not 1 to 64 characters of capital letters, digits and underscores, the first a letter.", "Name the currency in capitals, for example KRW or USD."),
            Self::OperationNotPinned => ("A trigger's call names an Operation kind the deploy declares no version of.", "Declare the operation kind in the file, or name one the project holds."),
            Self::ComparisonUnknown => ("A fact's unique comparison is not one the closed set names.", "Write `exact` or `ignoring_case`."),
            Self::LinkFieldIsFact => ("A link's field is also the name of a fact of its kind.", "Give the link a name no fact of the kind has: a start names a fact and a link by one name each."),
            Self::LinkTargetUnknown => ("A link's kind is no entity or agent kind of the file.", "Name an entity or an agent kind the file declares."),
            Self::LinkNodeKindUnknown => ("A link's node kind is no membership kind of the file.", "Name a membership kind the file declares."),
            Self::LinkNodeKindMembers => ("A link's node kind does not name both the kind and the linked kind among its member kinds.", "List both kinds in the membership kind's member_kinds."),
            Self::LinkNodeStateUnknown => ("A link's state is no node state of its node kind.", "Name one of the node_states of the membership kind."),
            Self::LinkAmbiguous => ("Two links of one kind name one target kind and one node kind, so the node a start begins could not name its field.", "Give one of the links another target kind or another node kind."),
            Self::RuleFactUnknown => ("A rule of the kind names a fact the kind does not list.", "Name a fact listed under the kind's facts, or add the fact to the kind."),
            Self::RuleSpanTypes => ("A rule's span names two facts that are not both times or both amounts.", "Name two time facts, or two amount facts, as the span's start and end."),
            Self::Kind(_) | Self::Fact(_) | Self::Unit(_) => ("A unit below refused the definition.", "Read the code: it is that unit's own."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Definitions, Fault};
    use crate::names::Names;
    use unit::records::Stateful;
    use unit::shelf::Stored;
    use unit::unique::Comparison;

    /// The definitions text of one entity kind whose `title` fact is unique by the operator `unique` names.
    fn definitions(unique: &str) -> String {
        format!(
            "{{\"kinds\":[{{\"name\":\"note\",\"atom\":\"entity\",\"access\":\"open\",\"state\":\"status\",\"first\":\"open\",\"steps\":[],\"facts\":[\
             {{\"name\":\"status\",\"sensitive\":false,\"required\":true,\"limits\":{{\"type\":\"text\",\"shortest\":1,\"longest\":8,\"format\":[\"letter\"],\"choices\":\"any\"}}}},\
             {{\"name\":\"title\",\"sensitive\":false,\"required\":false,\"limits\":{{\"type\":\"text\",\"shortest\":1,\"longest\":8,\"format\":[\"letter\",\"digit\",\"punctuation\"],\"choices\":\"any\"}},\"unique\":\"{unique}\"}}]}}]}}"
        )
    }

    fn shown<E: std::fmt::Debug>(failure: E) -> String {
        format!("{failure:?}")
    }

    /// The definitions file names the comparison by its operator, and the kind version it makes seals it (design.md 4.3;
    /// founder-rulings.md, 2026-11-29, "B").
    #[test]
    fn correct_the_definitions_name_a_unique_facts_comparison_and_it_is_sealed() -> Result<(), String> {
        let text = definitions("ignoring_case");
        let parsed = Definitions::parse(&text).map_err(shown)?;
        let names = Names::of(base::id::issue());
        let compiled = parsed.compile(&names, &text).map_err(shown)?;
        let attribute = names.attribute("title").map_err(shown)?;
        let kind = compiled.kinds().first().ok_or_else(|| String::from("no kind compiled"))?;
        match Stored::of(kind.class().number(), kind.name(), 1, kind.body()).map_err(shown)? {
            Stored::Entity(version) if version.body().unique_comparison(attribute) == Some(Comparison::ignoring_case()) => Ok(()),
            Stored::Entity(version) => Err(format!("the sealed kind's unique comparison: got {version:?}")),
            Stored::Agent(_) | Stored::Membership(_) | Stored::Operation(_) | Stored::Transaction(_) | Stored::Trigger(_) => Err(String::from("the sealed kind is no entity")),
        }
    }

    /// A comparison name outside the closed set is refused at the file's own code, line and field.
    #[test]
    fn correct_an_unknown_comparison_name_is_refused_with_its_code_line_and_field() -> Result<(), String> {
        let text = definitions("ignore_case");
        let refused = Definitions::parse(&text).err().ok_or_else(|| String::from("an unknown comparison parsed"))?;
        let right = refused.fault() == Fault::ComparisonUnknown && refused.line() > 0 && refused.field().contains("title") && refused.field().contains("unique");
        if right {
            Ok(())
        } else {
            Err(format!("an unknown comparison: fault {:?} line {} field {} code {}", refused.fault(), refused.line(), refused.field(), refused.code()))
        }
    }
}
