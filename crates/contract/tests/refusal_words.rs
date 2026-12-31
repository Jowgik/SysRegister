//! A refusal passed up from a unit below is shown with that unit's own words and next step, however many units passed it up (ADR 0005
//! section 5: "Refusals are the engine's codes, unchanged, with HTTP status by class ..., words and next step per code"); a code whose
//! unit writes no words is shown by its code and class alone, never by words made up for it. No assert macro (clippy.toml): each check
//! returns `Result<(), Failure>` (`support::failure`).

use action::refusal::Refusal as ActionRefusal;
use base::refusal::Refusal as UnitRefusal;
use contract::definitions::{Fault, Refused};
use contract::refusal::{Refusal, Repeat};
use engine::cause::Cause;
use engine::declaration::refusal::{FactRefusal, Refusal as DeclarationRefusal};
use engine::kind_rules::refusal::Rule;
use engine::refusal::Refusal as EngineRefusal;
use engine::timed::refusal::Refusal as TimedRefusal;
use node::refusal::Refusal as NodeRefusal;
use record::refusal::Refusal as RecordRefusal;
use serde_json::{Value, json};
use support::failure::{Failure, same};
use trigger::refusal::Refusal as TriggerRefusal;
use unit::refusal::Refusal as KindRefusal;

/// The words of JG201, as the abstract unit writes them.
const NOT_VERSION_7: (&str, &str) = ("The id is not a version 7 uuid.", "Let the engine make the id, or send a version 7 uuid.");

/// The words of JG1259, as the kind rules write them.
const MOVE_BREAKS_UNIT: (&str, &str) = ("A move to a kind version is refused because a unit of the organization breaks that version.", "Change the unit or the version so every unit holds it, then move again.");

/// The refusal is shown with this code, this class and these words, and nothing more.
fn shows(refusal: &Refusal, code: &str, class: &str, (says, next): (&str, &str)) -> Result<(), Failure> {
    same("the body of the refusal", &refusal.shown(), &json!({"code": code, "class": class, "says": says, "next": next})).map_err(|failure| failure.within(refusal))
}

#[test]
fn correct_a_refusal_of_the_abstract_unit_says_its_words_through_every_case_that_passes_it_up() -> Result<(), Failure> {
    let id = || UnitRefusal::IdNotVersion7;
    for (refusal, class) in [
        (Refusal::Unit(id()), "malformed"),
        (Refusal::Trigger(TriggerRefusal::Unit(id())), "forbidden"),
        (Refusal::Trigger(TriggerRefusal::Record(RecordRefusal::Unit(id()))), "forbidden"),
        (Refusal::Malformed(EngineRefusal::Unit(id())), "malformed"),
        (Refusal::Engine(EngineRefusal::Unit(id())), "internal"),
        (Refusal::Engine(EngineRefusal::Carry(Cause::Fact(FactRefusal::Declaration(DeclarationRefusal::Unit(id()))))), "internal"),
        (Refusal::Kind(KindRefusal::Action(ActionRefusal::Node(NodeRefusal::Record(RecordRefusal::Unit(id()))))), "internal"),
        (Refusal::Refused(Cause::Kind(Rule::Unit(KindRefusal::Unit(id())))), "refused"),
        (Refusal::Repeated(Repeat::new(Cause::Unit(id()), base::id::issue())), "refused"),
        (Refusal::Declaration(FactRefusal::Declaration(DeclarationRefusal::Record(RecordRefusal::Unit(id())))), "internal"),
        (Refusal::Node(NodeRefusal::Unit(id())), "internal"),
        (Refusal::Record(RecordRefusal::Unit(id())), "internal"),
    ] {
        shows(&refusal, "JG201", class, NOT_VERSION_7)?;
    }
    Ok(())
}

#[test]
fn correct_a_refusal_says_the_words_of_the_unit_that_owns_its_code() -> Result<(), Failure> {
    shows(&Refusal::Trigger(TriggerRefusal::KeyUnknown), "JG405", "forbidden", ("The proof names a key that is not among the keys given.", "Send the proof under a key the record holds."))?;
    let breaks = || Cause::Kind(Rule::MoveBreaksUnit);
    shows(&Refusal::Refused(breaks()), "JG1259", "refused", MOVE_BREAKS_UNIT)?;
    shows(&Refusal::Repeated(Repeat::new(breaks(), base::id::issue())), "JG1259", "refused", MOVE_BREAKS_UNIT)?;
    let firing = Refusal::Refused(Cause::Kind(Rule::Firing(TimedRefusal::FactMissing)));
    shows(&firing, "JG1414", "refused", ("A scheduled cause aims at a unit that lacks a fact its kind's call names as a source.", "State the fact on the unit, or fix the call's source."))
}

#[test]
fn correct_a_fault_of_the_definitions_passed_up_says_the_owning_units_words_with_its_line_and_field() -> Result<(), Failure> {
    let refused = Refusal::Definitions(Refused::new(Fault::Unit(UnitRefusal::IdNotVersion7), 3, "kinds.Note"));
    let (says, next) = NOT_VERSION_7;
    same("the body of a passed fault", &refused.shown(), &json!({"code": "JG201", "class": "malformed", "says": says, "next": next, "line": 3_usize, "field": "kinds.Note"}))?;
    let own = Refusal::Definitions(Refused::new(Fault::KindsEmpty, 1, "kinds")).shown();
    same("the words of the file's own fault", &own.get("says").and_then(Value::as_str), &Some("The file declares no kind."))
}

#[test]
fn correct_a_code_whose_unit_writes_no_words_is_shown_by_its_code_and_class_alone() -> Result<(), Failure> {
    for refusal in [Refusal::Refused(Cause::Record(RecordRefusal::HoldingBelowZero)), Refusal::Repeated(Repeat::new(Cause::Record(RecordRefusal::HoldingBelowZero), base::id::issue()))] {
        same("the body of the refusal", &refusal.shown(), &json!({"code": RecordRefusal::HoldingBelowZero.code(), "class": "refused"}))?;
    }
    Ok(())
}
