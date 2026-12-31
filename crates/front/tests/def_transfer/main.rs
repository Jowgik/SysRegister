//! The transfer step of an operation kind in the definitions file (ADR 0004; founder, 2026-12-01: "yes. transfer is an act, no?"): the
//! file's `{"transfer": {"from", "to", "currency", "amount"}}` compiled through the engine's own door (`Bound::path`) and expanded by
//! a call to the parts of one act, with a sale's start and its payment together. Tests use no assert macro (clippy.toml): each returns
//! `Result<(), Failure>`.

use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id;
use contract::definitions::Fault;
use contract::names::Names;
use contract::operation_def::OperationFile;
use support::failure::Failure;
use unit::operations::{Bound, Operation, ParameterType, Part, Place};
use unit::refusal::Refusal;
use unit::shelf::{Body, Class};

/// A payment received and a sale sold, as a file writes it: one operation kind, one act.
const PAID: &str = r#"{
  "name": "PaySale",
  "grant": "start",
  "parameters": [
    { "name": "payer", "type": { "unit": "Account" } },
    { "name": "till", "type": { "unit": "Account" } },
    { "name": "price", "type": "amount" },
    { "name": "label", "type": "text" }
  ],
  "steps": [
    { "start": { "unit": "sale", "kind": "Sale", "facts": [ { "fact": "label", "parameter": "label" } ] } },
    { "transfer": { "from": "payer", "to": "till", "currency": "KRW", "amount": "price" } }
  ],
  "attributes": [ { "name": "label", "sensitive": false } ]
}"#;

fn read(text: &str) -> Result<OperationFile, Failure> {
    Ok(serde_json::from_str(text)?)
}

fn compiled(text: &str, names: &Names) -> Result<(Class, Vec<u8>), Failure> {
    Ok(read(text)?.compile(names, text)?)
}

/// The file's body is the bytes the engine's door writes for the same operation made in Rust: no second maker.
#[test]
fn correct_the_transfer_step_makes_the_body_the_engines_door_makes() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let (class, bytes) = compiled(PAID, &names)?;
    let label = names.attribute("label")?;
    let krw = names.measure("KRW")?;
    let steps = vec![Bound::start("sale", "Sale", &[(label, "label")])?, Bound::path(krw, "price", "payer", "till")?];
    let parameters = [
        ("payer", ParameterType::Unit("Account".into())),
        ("till", ParameterType::Unit("Account".into())),
        ("price", ParameterType::Fact(FactType::Amount)),
        ("label", ParameterType::Fact(FactType::Text)),
    ];
    let by_hand = Operation::declared(&parameters, Primitive::Start, steps, &[(label, unit::records::Sensitivity::NotSensitive)])?;
    let mut expected = Vec::new();
    by_hand.put(&mut expected);
    if class == Class::Operation && bytes == expected { Ok(()) } else { Err(Failure::unequal("the class and the bytes the engine's door makes", &(Class::Operation, expected), &(class, bytes))) }
}

/// A call applies whole: its parts are the sale's start and the one move of the price, in the currency's measure, from the payer to the till.
#[test]
fn atomic_a_call_expands_to_the_start_and_the_transfer_together() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let (_class, bytes) = compiled(PAID, &names)?;
    let mut input = bytes.as_slice();
    let operation = Operation::get(&mut input)?;
    let (payer, till) = (id::issue(), id::issue());
    let price = FactValue::amount(25_000)?;
    let label = FactValue::text("sale 1")?;
    let parts = operation.call_with(&[("price", price), ("label", label)], &[("payer", payer), ("till", till)])?;
    let krw = names.measure("KRW")?;
    match parts.as_slice() {
        [Part::Start { .. }, Part::Path { measure, minor: 25_000, from: Place::Held(from), to: Place::Held(to) }] if *measure == krw && *from == payer && *to == till => Ok(()),
        other => Err(Failure::missing("start, then one move of 25000 KRW payer to till", other)),
    }
}

/// A call with no amount is refused `ArgumentMissing` (JG1226) and expands to no part.
#[test]
fn correct_a_call_with_no_amount_is_refused() -> Result<(), Failure> {
    let (_class, bytes) = compiled(PAID, &Names::of(id::issue()))?;
    let mut input = bytes.as_slice();
    let operation = Operation::get(&mut input)?;
    let label = FactValue::text("sale 1")?;
    match operation.call_with(&[("label", label)], &[("payer", id::issue()), ("till", id::issue())]) {
        Err(Refusal::ArgumentMissing) => Ok(()),
        other => Err(Failure::unrefused(&Refusal::ArgumentMissing, &other)),
    }
}

/// A currency that is no currency name is `MeasureNameMalformed` (JG1557); no body is made, so nothing can be written.
#[test]
fn correct_a_currency_that_is_not_a_name_is_refused() -> Result<(), Failure> {
    let text = PAID.replace("\"KRW\"", "\"krw\"");
    match read(&text)?.compile(&Names::of(id::issue()), &text) {
        Err(refused) if refused.fault() == Fault::MeasureNameMalformed => Ok(()),
        other => Err(Failure::unequal("the fault", &Fault::MeasureNameMalformed, &other)),
    }
}

/// An amount parameter that is no amount is `AmountNotAnAmount`; an account no parameter or earlier step names is `UnitUnknown`.
#[test]
fn correct_a_transfer_of_a_wrong_amount_or_an_unknown_account_is_refused() -> Result<(), Failure> {
    let wrong = PAID.replace("{ \"name\": \"price\", \"type\": \"amount\" }", "{ \"name\": \"price\", \"type\": \"number\" }");
    let unknown = PAID.replace("\"to\": \"till\"", "\"to\": \"nobody\"");
    let first = read(&wrong)?.compile(&Names::of(id::issue()), &wrong);
    let second = read(&unknown)?.compile(&Names::of(id::issue()), &unknown);
    match (first, second) {
        (Err(one), Err(two)) if one.fault() == Fault::Kind(Refusal::AmountNotAnAmount) && two.fault() == Fault::Kind(Refusal::UnitUnknown) => Ok(()),
        other => Err(Failure::unequal("the two faults", &(Refusal::AmountNotAnAmount, Refusal::UnitUnknown), &other)),
    }
}

/// The same file is the same bytes every time, and other bytes in another project (deterministic: the currency's measure is the project's).
#[test]
fn correct_the_same_file_is_the_same_bytes_in_a_project_and_other_in_another() -> Result<(), Failure> {
    let project = id::issue();
    let one = compiled(PAID, &Names::of(project))?;
    let two = compiled(PAID, &Names::of(project))?;
    let other = compiled(PAID, &Names::of(id::issue()))?;
    if one == two && one != other { Ok(()) } else { Err(Failure::unequal("the bytes of the file in one project, apart from another's", &one, &(two, other))) }
}
