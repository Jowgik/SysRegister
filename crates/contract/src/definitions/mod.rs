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
pub mod deploy_order;
mod entity_body;
pub mod fact_file;
pub mod kind_file;
pub mod limits_file;
pub mod lining;
pub mod link_def;
mod membership_body;
mod node_parameters;
mod operations;
mod parsing;
mod reader_error;
pub mod refused;
pub mod rule_def;
mod stating_limits;
pub mod transaction_def;
pub mod unique_file;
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
pub use unique_file::UniqueKeyFile;
pub use whole_file::Definitions;

use engine::declaration::refusal::FactRefusal;
use engine::words::{Said, Words};
use unit::refusal::Refusal as KindRefusal;

/// What went wrong in the definitions, each cause its own case with its own code (JG1540 to JG1559, JG1590 for a trigger's call
/// whose operation no version of is declared or held, JG1591 to JG1592 for a kind's rules, JG1631 for a ring of nested kinds, and JG1641
/// for a node parameter of a kind that is no membership kind).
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
    /// A nested membership kind of the file comes back to itself through the inner kinds the file's kinds name, so no kind of the
    /// ring can be declared after the kinds it nests, and no node of it could hold its inner node (`deploy_order`).
    NestingCycle,
    /// A `join_into` step's node is a parameter typed by a kind of the file that is no membership kind, so no node could be handed in for
    /// it (`node_parameters`; ADR 0020).
    JoinNodeNotMembership,
    /// A fact a kind marks as its business date is not of type `time` (docs/design/business-date.md; JG811).
    BusinessDateNotTime,
    /// A fact a kind marks as its business date is not required: the as-of read takes the date in force, and an absent value is no date
    /// (JG314).
    BusinessDateNotRequired,
}

base::coded! {
    Fault passes [Kind = 1, Fact = 2, Unit = 3]
    NotJson = base::Code::DefinitionsNotJson,
    ShapeWrong = base::Code::DefinitionsShapeWrong,
    KindsEmpty = base::Code::KindsEmpty,
    KindRepeated = base::Code::KindRepeated,
    FactRepeated = base::Code::FactRepeated,
    FactNameMalformed = base::Code::FactNameMalformed,
    StateFactMissing = base::Code::StateFactMissing,
    StateFactNotText = base::Code::StateFactNotText,
    FactConflict = base::Code::FactConflict,
    AtomNotBuilt = base::Code::AtomNotBuilt,
    FactNameUnknown = base::Code::FactNameUnknown,
    FactLimitsChanged = base::Code::FactLimitsChanged,
    MeasureNameMalformed = base::Code::MeasureNameMalformed,
    OperationNotPinned = base::Code::DefinitionsOperationNotPinned,
    ComparisonUnknown = base::Code::DefinitionsComparisonUnknown,
    LinkFieldIsFact = base::Code::LinkFieldIsFact,
    LinkTargetUnknown = base::Code::DefinitionsLinkTargetUnknown,
    LinkNodeKindUnknown = base::Code::LinkNodeKindUnknown,
    LinkNodeKindMembers = base::Code::LinkNodeKindMembers,
    LinkNodeStateUnknown = base::Code::LinkNodeStateUnknown,
    LinkAmbiguous = base::Code::LinkAmbiguous,
    RuleFactUnknown = base::Code::RuleFactUnknown,
    RuleSpanTypes = base::Code::RuleSpanTypes,
    NestingCycle = base::Code::NestingCycle,
    JoinNodeNotMembership = base::Code::JoinNodeNotMembership,
    BusinessDateNotTime = base::Code::DefinitionsBusinessDateNotTime,
    BusinessDateNotRequired = base::Code::DefinitionsBusinessDateNotRequired,
}

impl Fault {
    /// What the fault says and the next step, in words a developer reads; a refusal of a unit below shows that unit's code and says that
    /// unit's words.
    #[must_use]
    pub const fn words(&self) -> Said {
        match self {
            Self::NotJson => Said::Own(Words::new("The definitions text is not JSON: it ends early or breaks the syntax.", "Fix the JSON at the line named.")),
            Self::ShapeWrong => Said::Own(Words::new("The definitions text is not the file's shape: a field is missing, unknown or of another type.", "Write every field the file takes, each once, and no other.")),
            Self::KindsEmpty => Said::Own(Words::new("The file declares no kind.", "Declare at least one kind under kinds.")),
            Self::KindRepeated => Said::Own(Words::new("Two kinds carry one name.", "Give each kind its own name.")),
            Self::FactRepeated => Said::Own(Words::new("A kind names one fact twice.", "List each fact of a kind once.")),
            Self::FactNameMalformed => Said::Own(Words::new("A fact's name is not 1 to 64 characters of lowercase letters, digits and underscores, the first a letter.", "Name the fact in lowercase with underscores, for example unit_price.")),
            Self::StateFactMissing => Said::Own(Words::new("A kind's state names a fact the kind does not list.", "List the state's fact among the kind's facts, with type text.")),
            Self::StateFactNotText => Said::Own(Words::new("A kind's state fact is not of type text.", "Give the state's fact the type text.")),
            Self::FactConflict => Said::Own(Words::new("Two kinds name one fact with different limits or a different need.", "Give the fact the same limits in every kind that names it, or name them differently.")),
            Self::AtomNotBuilt => Said::Own(Words::new("The atom is one the file does not build.", "Use one of the atoms the file builds: entity, agent, transaction, membership, operation or trigger.")),
            Self::FactNameUnknown => Said::Own(Words::new("The project declares no fact of this name.", "Check the name; the kind's facts are listed at GET /v1/walls/{wall}/kinds.")),
            Self::FactLimitsChanged => Said::Own(Words::new("A wall already declares a fact of this name with other limits or another need, and a declaration is never changed.", "Keep the fact's limits as they were, or name the changed fact differently.")),
            Self::MeasureNameMalformed => Said::Own(Words::new("A measure's name is not 1 to 64 characters of capital letters, digits and underscores, the first a letter.", "Name the currency in capitals, for example KRW or USD.")),
            Self::OperationNotPinned => Said::Own(Words::new("A trigger's call names an Operation kind the deploy declares no version of.", "Declare the operation kind in the file, or name one the project holds.")),
            Self::ComparisonUnknown => Said::Own(Words::new("A fact's unique comparison is not one the closed set names.", "Write `exact` or `ignoring_case`.")),
            Self::LinkFieldIsFact => Said::Own(Words::new("A link's field is also the name of a fact of its kind.", "Give the link a name no fact of the kind has: a start names a fact and a link by one name each.")),
            Self::LinkTargetUnknown => Said::Own(Words::new("A link's kind is no entity or agent kind of the file.", "Name an entity or an agent kind the file declares.")),
            Self::LinkNodeKindUnknown => Said::Own(Words::new("A link's node kind is no membership kind of the file.", "Name a membership kind the file declares.")),
            Self::LinkNodeKindMembers => Said::Own(Words::new("A link's node kind does not name both the kind and the linked kind among its member kinds.", "List both kinds in the membership kind's member_kinds.")),
            Self::LinkNodeStateUnknown => Said::Own(Words::new("A link's state is no node state of its node kind.", "Name one of the node_states of the membership kind.")),
            Self::LinkAmbiguous => Said::Own(Words::new("Two links of one kind name one target kind and one node kind, so the node a start begins could not name its field.", "Give one of the links another target kind or another node kind.")),
            Self::RuleFactUnknown => Said::Own(Words::new("A rule of the kind names a fact the kind does not list.", "Name a fact listed under the kind's facts, or add the fact to the kind.")),
            Self::RuleSpanTypes => Said::Own(Words::new("A rule's span names two facts that are not both times or both amounts.", "Name two time facts, or two amount facts, as the span's start and end.")),
            Self::NestingCycle => Said::Own(Words::new("A nested membership kind comes back to itself through the inner kinds the file names, so no node of it could hold its inner node.", "Nest each kind in a kind that does not nest it, or make one kind of the ring flat.")),
            Self::JoinNodeNotMembership => Said::Own(Words::new("A join_into step's node is a parameter of a kind that is no membership kind.", "Type the node's parameter by the membership kind whose node the units join.")),
            Self::BusinessDateNotTime => Said::Own(Words::new("A fact a kind marks as its business date is not of type time.", "Mark a fact whose limits have type time as the kind's business date.")),
            Self::BusinessDateNotRequired => Said::Own(Words::new("A fact a kind marks as its business date is not required.", "Mark the business date fact required, so every version carries the date in force.")),
            Self::Kind(passed) => passed.words(),
            Self::Fact(passed) => passed.words(),
            Self::Unit(passed) => passed.words(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Definitions, Fault, Refused};
    use crate::names::Names;
    use support::failure::Failure;
    use support::row::Coded;
    use unit::records::Stateful;
    use unit::shelf::Stored;
    use unit::unique::Comparison;
    use unit::refusal::Refusal as KindRefusal;

    /// The definitions text of one entity kind whose `title` fact is unique by the operator `unique` names.
    fn definitions(unique: &str) -> String {
        format!(
            "{{\"kinds\":[{{\"name\":\"note\",\"atom\":\"entity\",\"access\":\"open\",\"state\":\"status\",\"first\":\"open\",\"steps\":[],\"facts\":[\
             {{\"name\":\"status\",\"sensitive\":false,\"required\":true,\"limits\":{{\"type\":\"text\",\"shortest\":1,\"longest\":8,\"format\":[\"letter\"],\"choices\":\"any\"}}}},\
             {{\"name\":\"title\",\"sensitive\":false,\"required\":false,\"limits\":{{\"type\":\"text\",\"shortest\":1,\"longest\":8,\"format\":[\"letter\",\"digit\",\"punctuation\"],\"choices\":\"any\"}},\"unique\":\"{unique}\"}}]}}]}}"
        )
    }

    /// The refusal of the definitions as this crate's own tests hold it: `support` is built on the crate without its tests, whose
    /// refusal is another type.
    impl Coded for Refused {
        fn code(&self) -> &'static str {
            Self::code(self)
        }
    }

    /// The definitions file names the comparison by its operator, and the kind version it makes seals it (design.md 4.3;
    /// founder-rulings.md, 2026-11-29, "B").
    #[test]
    fn correct_the_definitions_name_a_unique_facts_comparison_and_it_is_sealed() -> Result<(), Failure> {
        let text = definitions("ignoring_case");
        let parsed = Definitions::parse(&text)?;
        let names = Names::of(base::id::issue());
        let compiled = parsed.compile(&names, &text)?;
        let attribute = names.attribute("title")?;
        let kind = compiled.kinds().first().ok_or_else(|| Failure::missing("a compiled kind", &text))?;
        match Stored::of(kind.class().number(), kind.name(), 1, kind.body())? {
            Stored::Entity(version) if version.body().unique_comparison(attribute) == Some(Comparison::ignoring_case()) => Ok(()),
            Stored::Entity(version) => Err(Failure::unequal("the sealed kind's unique comparison", &Comparison::ignoring_case(), &version)),
            other @ (Stored::Agent(_) | Stored::Membership(_) | Stored::Operation(_) | Stored::Transaction(_) | Stored::Trigger(_)) => Err(Failure::missing("an entity kind", &other)),
        }
    }

    /// A comparison name outside the closed set is refused at the file's own code, line and field.
    #[test]
    fn correct_an_unknown_comparison_name_is_refused_with_its_code_line_and_field() -> Result<(), Failure> {
        let text = definitions("ignore_case");
        let refused = Definitions::parse(&text).err().ok_or_else(|| Failure::missing("a refusal of an unknown comparison", &text))?;
        let right = refused.fault() == Fault::ComparisonUnknown && refused.line() > 0 && refused.field().contains("title") && refused.field().contains("unique");
        if right {
            Ok(())
        } else {
            Err(Failure::unequal("the fault of an unknown comparison, on its line and field", &Fault::ComparisonUnknown, &refused))
        }
    }

    /// The definitions text of one entity kind with a state step open to approved and fields written as given.
    fn marked_definitions(fixed: &str, final_states: &str) -> String {
        format!(
            "{{\"kinds\":[{{\"name\":\"note\",\"atom\":\"entity\",\"access\":\"open\",\"state\":\"status\",\"first\":\"open\",\"steps\":[{{\"from\":\"open\",\"to\":\"approved\"}}],\"facts\":[\
             {{\"name\":\"status\",\"sensitive\":false,\"required\":true,\"limits\":{{\"type\":\"text\",\"shortest\":1,\"longest\":8,\"format\":[\"letter\"],\"choices\":\"any\"}}}},\
             {{\"name\":\"title\",\"sensitive\":false,\"required\":false,\"limits\":{{\"type\":\"text\",\"shortest\":1,\"longest\":8,\"format\":[\"letter\",\"digit\",\"punctuation\"],\"choices\":\"any\"}},\"fixed\":{fixed}}}],\"final_states\":{final_states}}}]}}"
        )
    }

    /// A fixed fact and a final state named by the definitions file are sealed in the kind version and read back.
    #[test]
    fn correct_the_definitions_seal_a_fixed_fact_and_a_final_state() -> Result<(), Failure> {
        let text = marked_definitions("true", "[\"approved\"]");
        let parsed = Definitions::parse(&text)?;
        let names = Names::of(base::id::issue());
        let compiled = parsed.compile(&names, &text)?;
        let attribute = names.attribute("title")?;
        let kind = compiled.kinds().first().ok_or_else(|| Failure::missing("a compiled kind", &text))?;
        match Stored::of(kind.class().number(), kind.name(), 1, kind.body())? {
            Stored::Entity(version) if version.body().is_fixed(attribute) && version.body().is_final("approved") => Ok(()),
            Stored::Entity(version) => Err(Failure::unequal("the sealed fixed fact and final state", &(true, true), &(version.body().is_fixed(attribute), version.body().is_final("approved")))),
            other @ (Stored::Agent(_) | Stored::Membership(_) | Stored::Operation(_) | Stored::Transaction(_) | Stored::Trigger(_)) => Err(Failure::missing("an entity kind", &other)),
        }
    }

    /// The definitions text of one entity kind with two facts and one ordered unique key written as `unique` is.
    fn keyed_definitions(unique: &str) -> String {
        format!(
            "{{\"kinds\":[{{\"name\":\"note\",\"atom\":\"entity\",\"access\":\"open\",\"state\":\"status\",\"first\":\"open\",\"steps\":[],\"facts\":[\
             {{\"name\":\"status\",\"sensitive\":false,\"required\":true,\"limits\":{{\"type\":\"text\",\"shortest\":1,\"longest\":8,\"format\":[\"letter\"],\"choices\":\"any\"}}}},\
             {{\"name\":\"title\",\"sensitive\":false,\"required\":false,\"limits\":{{\"type\":\"text\",\"shortest\":1,\"longest\":8,\"format\":[\"letter\",\"digit\",\"punctuation\"],\"choices\":\"any\"}}}},\
             {{\"name\":\"code\",\"sensitive\":false,\"required\":false,\"limits\":{{\"type\":\"text\",\"shortest\":1,\"longest\":8,\"format\":[\"letter\",\"digit\",\"punctuation\"],\"choices\":\"any\"}}}}],\"unique\":{unique}}}]}}"
        )
    }

    /// A kind's ordered unique key reads back from the sealed body with its facts in the declared order.
    #[test]
    fn correct_the_definitions_seal_an_ordered_unique_key_and_read_it_back_in_order() -> Result<(), Failure> {
        let text = keyed_definitions("[[\"code\",\"title\"]]");
        let parsed = Definitions::parse(&text)?;
        let names = Names::of(base::id::issue());
        let compiled = parsed.compile(&names, &text)?;
        let kind = compiled.kinds().first().ok_or_else(|| Failure::missing("a compiled kind", &text))?;
        match Stored::of(kind.class().number(), kind.name(), 1, kind.body())? {
            Stored::Entity(version) => {
                let keys: Vec<Vec<base::id::Uuid>> = version.body().unique_keys().iter().map(|key| key.attributes().collect()).collect();
                let want = vec![vec![names.attribute("code")?, names.attribute("title")?]];
                if keys == want {
                    Ok(())
                } else {
                    Err(Failure::unequal("the ordered unique keys read back", &want, &keys))
                }
            }
            other @ (Stored::Agent(_) | Stored::Membership(_) | Stored::Operation(_) | Stored::Transaction(_) | Stored::Trigger(_)) => Err(Failure::missing("an entity kind", &other)),
        }
    }

    /// The fixed mark's old name is refused as an unknown field, and an unknown or outgoing final state is refused.
    #[test]
    fn correct_the_definitions_refuse_an_unknown_or_outgoing_final_state() -> Result<(), Failure> {
        let old_name = marked_definitions("false", "[\"approved\"]").replace("\"fixed\":false", "\"write_once\":true");
        let refused_old_name = Definitions::parse(&old_name).err().ok_or_else(|| Failure::missing("a refusal of the fixed mark's old name", &old_name))?;
        if refused_old_name.fault() != Fault::ShapeWrong || !refused_old_name.field().contains("unknown field `write_once`") {
            return Err(Failure::unequal("the refusal of the fixed mark's old name", &"ShapeWrong, unknown field `write_once`", &refused_old_name));
        }
        let names = Names::of(base::id::issue());
        let unknown = marked_definitions("false", "[\"missing\"]");
        let refused = Definitions::parse(&unknown).err().ok_or_else(|| Failure::missing("a refusal of an unknown final state", &unknown))?;
        let outgoing = marked_definitions("false", "[\"open\"]");
        let refused_outgoing = Definitions::parse(&outgoing).and_then(|read| read.compile(&names, &outgoing)).err().ok_or_else(|| Failure::missing("a refusal of an outgoing final state", &outgoing))?;
        let right = matches!(refused.fault(), Fault::Kind(unit::refusal::Refusal::StateUnknown))
            && matches!(refused_outgoing.fault(), Fault::Kind(unit::refusal::Refusal::FinalStateReopened));
        if right {
            Ok(())
        } else {
            Err(Failure::unequal("the refusals of an unknown and an outgoing final state", &"StateUnknown and FinalStateReopened", &(refused.fault(), refused_outgoing.fault())))
        }
    }

    /// A kind's ordered unique key refuses an empty key, a repeated fact and a fact the kind does not list.
    #[test]
    fn correct_a_kinds_ordered_unique_key_empty_repeated_or_unknown_is_refused() -> Result<(), Failure> {
        let cases = [("[[\"title\",\"title\"]]", KindRefusal::AttributeRepeated), ("[[\"title\",\"absent\"]]", KindRefusal::AttributeNotInKind), ("[[]]", KindRefusal::UniqueKeyEmpty)];
        for (entry, want) in cases {
            let text = keyed_definitions(entry);
            let refused = Definitions::parse(&text).err().ok_or_else(|| Failure::missing("a refusal of the ordered key", &text))?;
            let got = refused.fault();
            if !matches!(got, Fault::Kind(ref kind) if *kind == want) {
                return Err(Failure::unequal("the fault of the ordered unique key", &want, &got));
            }
        }
        Ok(())
    }
}
