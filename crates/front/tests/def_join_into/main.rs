//! The step of the definitions file that joins units into a node that stands (ADR 0020, decision 3): an operation starts a booking and
//! joins it into the class handed in, and a node parameter typed by a kind that is no membership kind is refused at the file. The
//! grammar of the engine's own step is `crates/unit/tests/join_into.rs`. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), Failure>`.

use base::id;
use contract::definitions::{Definitions, Fault, Refused};
use contract::names::Names;
use support::failure::Failure;
use unit::operations::{Joins, Operation, Part, Place};
use unit::refusal::Refusal;
use unit::shelf::{Body, Class};

/// A booking, a class of bookings, and the operation that starts a booking and joins it into the class handed in.
const STUDIO: &str = r#"{
  "kinds": [
    {
      "name": "Booking",
      "atom": "entity",
      "access": "open",
      "state": "booking_state",
      "first": "confirmed",
      "steps": [],
      "facts": [
        {"name": "booking_state", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 12, "format": ["letter"], "choices": "any"}}
      ]
    },
    {
      "name": "Class",
      "atom": "membership",
      "access": "open",
      "state": "class_state",
      "first": "open",
      "steps": [],
      "facts": [
        {"name": "class_state", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 8, "format": ["letter"], "choices": "any"}}
      ],
      "membership": {
        "node_states": ["open"],
        "member_states": ["confirmed"],
        "member_kinds": ["Booking"],
        "counts": [{"node_state": "open", "member_state": "confirmed", "per_node": {"type": "any"}, "per_member": {"type": "any"}}],
        "pairs": "any",
        "duplicates": "allowed",
        "direction": "flat"
      }
    },
    {
      "name": "Book",
      "atom": "operation",
      "access": "open",
      "state": "",
      "first": "",
      "steps": [],
      "facts": [],
      "operation": {
        "name": "Book",
        "grant": "join",
        "parameters": [{"name": "class", "type": {"unit": "Class"}}],
        "steps": [
          {"start": {"unit": "booking", "kind": "Booking", "facts": []}},
          {"join_into": {"node": "class", "first": "booking", "others": []}}
        ],
        "attributes": []
      }
    }
  ]
}"#;

/// `STUDIO` with `was` written as `now`.
fn written(was: &str, now: &str) -> Result<String, Failure> {
    if STUDIO.contains(was) { Ok(STUDIO.replacen(was, now, 1)) } else { Err(Failure::missing("the text to write otherwise", was)) }
}

/// The refusal of `text`, read and compiled.
fn refused(text: &str) -> Result<Refused, Failure> {
    let made = Definitions::parse(text).and_then(|parsed| parsed.compile(&Names::of(id::issue()), text));
    made.err().ok_or_else(|| Failure::missing("a refusal of the file", text))
}

/// The operation kind the file `text` declares, read back from the body the file makes.
fn operation(text: &str) -> Result<Operation, Failure> {
    let compiled = Definitions::parse(text)?.compile(&Names::of(id::issue()), text)?;
    let kind = compiled.kinds().iter().find(|kind| kind.class() == Class::Operation).ok_or_else(|| Failure::missing("a compiled operation", text))?;
    let mut body = kind.body();
    Ok(Operation::get(&mut body)?)
}

/// A call of the operation flattens to one start and one join of the class handed in.
#[test]
fn correct_a_booking_joined_into_a_class_flattens_to_one_start_and_one_join() -> Result<(), Failure> {
    let class = id::issue();
    let parts = operation(STUDIO)?.call_with(&[], &[("class", class)])?;
    let booking = Place::Made { scope: 0, name: String::from("booking") };
    match parts.as_slice() {
        [Part::Start { unit, kind, .. }, Part::Join { into: Joins::Standing(node), members }] if unit == "booking" && kind == "Booking" && *node == class && members.as_slice() == std::slice::from_ref(&booking) => Ok(()),
        other => Err(Failure::missing("one start of the booking and one join of it into the class", other)),
    }
}

/// A node parameter typed by an entity kind of the file is refused `JoinNodeNotMembership` (JG1641), at the parameter.
#[test]
fn enforced_a_join_into_a_parameter_of_another_kind_is_refused_jg1641() -> Result<(), Failure> {
    let refused = refused(&written(r#""type": {"unit": "Class"}"#, r#""type": {"unit": "Booking"}"#)?)?;
    if refused.fault() == Fault::JoinNodeNotMembership && refused.code() == "JG1641" && refused.field() == "kinds.Book.parameters.class" && refused.line() > 1 {
        Ok(())
    } else {
        Err(Failure::unequal("the fault, its code and its field, past line 1", &(Fault::JoinNodeNotMembership, "JG1641", "kinds.Book.parameters.class"), &refused))
    }
}

/// A kind the file does not declare is left to the engine, which holds the project's kinds.
#[test]
fn correct_a_node_parameter_of_a_kind_the_file_does_not_declare_compiles() -> Result<(), Failure> {
    let made = operation(&written(r#""type": {"unit": "Class"}"#, r#""type": {"unit": "Course"}"#)?)?;
    let units: Vec<(&str, &str)> = made.unit_parameters().collect();
    if units == [("class", "Course")] { Ok(()) } else { Err(Failure::unequal("the unit parameters", &[("class", "Course")], &units)) }
}

/// A node that is no unit parameter is the kind unit's `UnitUnknown` (JG1281), and a step that names a kind of its own is not the file's
/// shape.
#[test]
fn enforced_a_node_that_is_no_unit_parameter_and_a_kind_on_the_step_are_refused() -> Result<(), Failure> {
    let unnamed = refused(&written(r#""node": "class""#, r#""node": "booking""#)?)?;
    if unnamed.fault() != Fault::Kind(Refusal::UnitUnknown) || unnamed.code() != "JG1281" {
        return Err(Failure::unequal("the fault of a unit a step makes named as the node", &Fault::Kind(Refusal::UnitUnknown), &unnamed));
    }
    let kinded = refused(&written(r#""node": "class""#, r#""kind": "Class", "node": "class""#)?)?;
    if kinded.fault() == Fault::ShapeWrong && kinded.field().contains("kind") { Ok(()) } else { Err(Failure::unequal("the fault of a kind on the step", &Fault::ShapeWrong, &kinded)) }
}
