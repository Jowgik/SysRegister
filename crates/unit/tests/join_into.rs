//! An operation step joins units into a node that stands, handed in as a unit parameter of its membership kind (ADR 0020, decision 3;
//! docs/design.md 4.1, 4.2): a booking started and joined into its class flattens to one start and one join. The writer's own part is
//! `crates/engine/tests/join_into`, and the file's is `crates/front/tests/def_join_into`. No assert macro (clippy.toml): each returns
//! `Result<(), Failure>`.

use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id;
use support::failure::Failure;
use transaction::refusal::Refusal as TransactionRefusal;
use unit::operations::{Action, Arguments, Bound, Chain, Joins, Once, Operation, Parameter, ParameterType, Part, Place, Step};
use unit::refusal::Refusal;
use unit::shelf::Body;

/// The kind of the units these operations start and are handed.
const BOOKING: &str = "booking";
/// The membership kind of the node they are handed.
const CLASS: &str = "class";

fn class() -> ParameterType {
    ParameterType::Unit(String::from(CLASS))
}

fn text() -> ParameterType {
    ParameterType::Fact(FactType::Text)
}

/// The refusal `got` gives, or that it gave none.
fn refused<T>(got: Result<T, Refusal>, want: &Refusal, what: &str) -> Result<(), Failure> {
    match got {
        Err(refusal) if refusal == *want => Ok(()),
        Err(refusal) => Err(Failure::unrefused(want, &refusal).within(what)),
        Ok(_) => Err(Failure::unrefused(want, "it was taken").within(what)),
    }
}

/// The operation that starts a booking and joins it, and the units `others`, into the class handed in.
fn book(parameters: &[(&str, ParameterType)], others: &[&str]) -> Result<Operation, Refusal> {
    Operation::declared(parameters, Primitive::Join, vec![Bound::start("booking", BOOKING, &[])?, Bound::join_into("class", "booking", others)?], &[])
}

/// One start and one join of the class handed in, the unit started its first member and a unit handed in after it.
#[test]
fn correct_a_booking_started_and_joined_into_its_class_is_one_start_and_one_join() -> Result<(), Failure> {
    let (class_node, guest) = (id::issue(), id::issue());
    let operation = book(&[("class", class()), ("guest", ParameterType::Unit(String::from(BOOKING)))], &["guest"])?;
    let got = operation.call_with(&[], &[("class", class_node), ("guest", guest)])?;
    let want = vec![
        Part::Start { scope: 0, unit: String::from("booking"), kind: String::from(BOOKING), facts: Vec::new() },
        Part::Join { into: Joins::Standing(class_node), members: vec![Place::Made { scope: 0, name: String::from("booking") }, Place::Held(guest)] },
    ];
    if got == want { Ok(()) } else { Err(Failure::unequal("the parts of the booking", &want, &got)) }
}

/// A stored kind reads back as it was declared, so a wall expands the step from the version it holds.
#[test]
fn deterministic_the_step_is_read_back_from_the_bytes_of_the_kind() -> Result<(), Failure> {
    let operation = book(&[("class", class())], &[])?;
    let mut bytes = Vec::new();
    operation.put(&mut bytes);
    let mut input = bytes.as_slice();
    let read = Operation::get(&mut input)?;
    if read == operation && input.is_empty() { Ok(()) } else { Err(Failure::unequal("the operation read back, with no byte left", &operation, &(read, input))) }
}

/// The step needs the Join grant and no State: it states no fact of the node.
#[test]
fn enforced_a_join_of_a_node_that_stands_needs_the_join_grant() -> Result<(), Failure> {
    let join = |parameter: &str| Bound::join_into("class", parameter, &[]);
    refused(Operation::declared(&[("class", class()), ("guest", ParameterType::Unit(String::from(BOOKING)))], Primitive::State, vec![join("guest")?], &[]), &Refusal::GrantNotInExpansion, "a grant the step does not call")?;
    let guarded = [("class", Parameter::Required(class())), ("guest", Parameter::Optional(ParameterType::Unit(String::from(BOOKING))))];
    let steps = vec![Step::Once(Once::when("guest", Action::Primitive(join("guest")?))?)];
    let operation = Operation::varying(&guarded, Primitive::Join, steps, &[])?;
    let flat = Chain::of(&operation, |_name| None)?.call(&Arguments::of(&[], &[("class", id::issue()), ("guest", id::issue())]))?;
    let grants: Vec<Primitive> = flat.grants().iter().cloned().collect();
    if grants == [Primitive::Join] { Ok(()) } else { Err(Failure::unequal("the grants of the call", &[Primitive::Join], &grants)) }
}

/// The node is only a unit handed in: a unit a step makes, a fact parameter and a name nothing declares are refused, as is a member no
/// earlier step makes.
#[test]
fn enforced_a_node_that_is_no_unit_parameter_and_a_member_that_is_no_unit_are_refused_jg1281() -> Result<(), Failure> {
    let made = vec![Bound::start("class", BOOKING, &[])?, Bound::start("booking", BOOKING, &[])?, Bound::join_into("class", "booking", &[])?];
    refused(Operation::declared(&[], Primitive::Join, made, &[]), &Refusal::UnitUnknown, "a unit a step makes as the node")?;
    refused(book(&[("class", text())], &[]), &Refusal::UnitUnknown, "a fact parameter as the node")?;
    refused(book(&[], &[]), &Refusal::UnitUnknown, "a name nothing declares as the node")?;
    refused(book(&[("class", class())], &["ghost"]), &Refusal::UnitUnknown, "a member nothing makes")
}

/// Each unit that joins is one membership of the act, held to its ceiling before any part is made.
#[test]
fn load_the_units_that_join_are_counted_against_the_ceiling_of_an_act() -> Result<(), Failure> {
    let fields = std::collections::BTreeMap::from([(String::from("guest"), ParameterType::Unit(String::from(BOOKING)))]);
    let parameters = [("class", Parameter::Required(class())), ("guests", Parameter::List(fields))];
    let each = Step::each("guests", vec![Once::Always(Action::Primitive(Bound::join_into("class", "guest", &[])?))])?;
    let operation = Operation::varying(&parameters, Primitive::Join, vec![each], &[])?;
    let chain = Chain::of(&operation, |_name| None)?;
    let class_node = id::issue();
    let of = |count: usize| {
        let nothing: [(&str, FactValue); 0] = [];
        let guests = (0..count).map(|_each| unit::operations::Item::of(&nothing, &[("guest", id::issue())])).collect();
        chain.call(&Arguments::of(&nothing, &[("class", class_node)]).listing("guests", guests)).map(|flat| flat.parts().len())
    };
    let (full, over) = (200_usize, 201_usize);
    let within = of(full)?;
    if within != full {
        return Err(Failure::unequal("the joins of a full act", &full, &within));
    }
    refused(of(over),&Refusal::Transaction(TransactionRefusal::MembershipsOverCeiling), "one join over the ceiling")
}
