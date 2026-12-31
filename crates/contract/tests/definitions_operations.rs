//! The definitions file's variable operations, guards, business date, fold operands and transfer grant word, each compiled through
//! the engine's own door. No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id;
use contract::definitions::{Definitions, Fault};
use contract::names::Names;
use operators::rule::{Filter, Fold, Holder, Operand, Operator, Rule};
use support::failure::Failure;
use unit::membership::Membership;
use unit::operations::{Action, Arguments, Chain, Item, Once, Operation, Part, Place, Step};
use unit::records::{BusinessDate, Stateful};
use unit::shelf::Body;

/// The operation kinds: `Lines` takes a list and an optional unit, and `Outer` calls `Inner` with its own title.
const VARIABLE: &str = r#"{
  "kinds": [
    {
      "name": "Lines", "atom": "operation", "access": "open", "state": "", "first": "", "steps": [], "facts": [],
      "operation": {
        "name": "Lines", "grant": "start",
        "parameters": [
          {"name": "lines", "list": [{"name": "title", "type": "text"}]},
          {"name": "on", "type": {"unit": "Line"}, "optional": true},
          {"name": "tag", "type": "text"}
        ],
        "steps": [
          {"each": {"list": "lines", "steps": [{"start": {"unit": "made", "kind": "Line", "facts": [{"fact": "title", "parameter": "title"}]}}]}},
          {"when": {"parameter": "on", "step": {"state": {"unit": "on", "facts": [{"fact": "note", "parameter": "tag"}]}}}}
        ],
        "attributes": [{"name": "title", "sensitive": false}, {"name": "note", "sensitive": false}]
      }
    },
    {
      "name": "Outer", "atom": "operation", "access": "open", "state": "", "first": "", "steps": [], "facts": [],
      "operation": {
        "name": "Outer", "grant": "start",
        "parameters": [{"name": "title", "type": "text"}],
        "steps": [{"call": {"operation": "Inner", "arguments": {"title": "title"}}}],
        "attributes": []
      }
    }
  ]
}"#;

/// `VARIABLE` compiled, with the operation kind named `name`.
fn operation(text: &str, names: &Names, name: &str) -> Result<Operation, Failure> {
    let compiled = Definitions::parse(text)?.compile(names, text)?;
    let kind = compiled.kinds().iter().find(|kind| kind.name() == name).ok_or_else(|| Failure::missing("an operation kind", &name))?;
    let mut body = kind.body();
    Ok(Operation::get(&mut body)?)
}

#[test]
fn correct_optional_and_list_parameters_and_guarded_and_each_steps_compile_and_flatten() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let lines = operation(VARIABLE, &names, "Lines")?;
    let chain = Chain::of(&lines, |_name| None)?;
    let items = vec![Item::of(&[("title", FactValue::text("one")?)], &[])];
    let listed = Arguments::of(&[("tag", FactValue::text("a tag")?)], &[]).listing("lines", items);
    let flat = chain.call(&listed)?;
    if flat.parts().len() != 1 || !matches!(flat.parts().first(), Some(Part::Start { .. })) {
        return Err(Failure::unequal("the one start of the list item without the optional unit", &1, &flat.parts().len()));
    }
    let on = id::issue();
    let with_unit = listed.with_unit("on", on);
    let flat = chain.call(&with_unit)?;
    match flat.parts() {
        [Part::Start { .. }, Part::State { unit, .. }] if *unit == Place::Held(on) => {}
        other => return Err(Failure::missing("one start and the guarded state of the optional unit", other)),
    }
    let outer = operation(VARIABLE, &names, "Outer")?;
    match outer.steps() {
        [Step::Once(Once::Always(Action::Call(nested)))] if nested.operation() == "Inner" => Ok(()),
        other => Err(Failure::missing("one nested call of Inner", other)),
    }
}

const DATED: &str = r#"{
  "kinds": [
    {
      "name": "Invoice", "atom": "entity", "access": "open", "state": "status", "first": "open", "steps": [],
      "facts": [
        {"name": "status", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 8, "format": ["letter"], "choices": "any"}},
        {"name": "posted_on", "sensitive": false, "required": true, "business_date": true, "limits": {"type": "time", "earliest": 0, "latest": 9000000000000000}}
      ]
    },
    {
      "name": "Post", "atom": "operation", "access": "open", "state": "", "first": "", "steps": [], "facts": [],
      "operation": {
        "name": "Post", "grant": "state",
        "parameters": [{"name": "invoice", "type": {"unit": "Invoice"}}, {"name": "to", "type": "text"}],
        "steps": [{"state": {"unit": "invoice", "facts": [{"fact": "status", "parameter": "to"}]}}],
        "attributes": [{"name": "status", "sensitive": false}],
        "guards": [{"left": {"fact": "posted_on"}, "operator": "less_than_or_equal", "right": "act_time"}]
      }
    }
  ]
}"#;

#[test]
fn correct_a_business_date_marker_and_a_posting_time_guard_compile() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let compiled = Definitions::parse(DATED)?.compile(&names, DATED)?;
    let invoice = compiled.kinds().iter().find(|kind| kind.name() == "Invoice").ok_or_else(|| Failure::missing("the Invoice kind", DATED))?;
    let date = names.attribute("posted_on")?;
    let marked = match unit::shelf::Stored::of(invoice.class().number(), invoice.name(), 1, invoice.body())? {
        unit::shelf::Stored::Entity(version) => version.body().business_date() == BusinessDate::Marked(date),
        other @ (unit::shelf::Stored::Agent(_)
        | unit::shelf::Stored::Membership(_)
        | unit::shelf::Stored::Operation(_)
        | unit::shelf::Stored::Transaction(_)
        | unit::shelf::Stored::Trigger(_)) => return Err(Failure::missing("an entity kind", &other)),
    };
    let post = operation(DATED, &names, "Post")?;
    if marked && post.guards().each().count() == 1 && post.steps().len() == 1 {
        Ok(())
    } else {
        Err(Failure::unequal("the business date marker and the one guard", &(true, 1_usize, 1_usize), &(marked, post.guards().each().count(), post.steps().len())))
    }
}

#[test]
fn enforced_a_business_date_that_is_not_a_time_or_not_required_is_refused() -> Result<(), Failure> {
    let not_time = DATED.replace("\"type\": \"time\", \"earliest\": 0, \"latest\": 9000000000000000", "\"type\": \"text\", \"shortest\": 1, \"longest\": 8, \"format\": [\"letter\"], \"choices\": \"any\"");
    let optional = DATED.replace("\"name\": \"posted_on\", \"sensitive\": false, \"required\": true", "\"name\": \"posted_on\", \"sensitive\": false, \"required\": false");
    let first = Definitions::parse(&not_time).err().ok_or_else(|| Failure::missing("a refusal of a non-time business date", &not_time))?;
    let second = Definitions::parse(&optional).err().ok_or_else(|| Failure::missing("a refusal of an optional business date", &optional))?;
    let right = first.fault() == Fault::BusinessDateNotTime && first.code() == "JG1642" && second.fault() == Fault::BusinessDateNotRequired && second.code() == "JG1643";
    if right { Ok(()) } else { Err(Failure::unequal("the faults of a non-time and an optional business date", &(Fault::BusinessDateNotTime, Fault::BusinessDateNotRequired), &(first.fault(), second.fault()))) }
}

const BILL: &str = r#"{
  "kinds": [
    {
      "name": "Bill", "atom": "membership", "access": "open", "state": "bill_state", "first": "open", "steps": [],
      "facts": [
        {"name": "bill_state", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 8, "format": ["letter"], "choices": "any"}},
        {"name": "total", "sensitive": false, "required": false, "limits": {"type": "amount", "least": 0, "most": 1000000}}
      ],
      "membership": {
        "node_states": ["open"], "member_states": ["open", "done"], "member_kinds": ["Line"],
        "counts": [
          {"node_state": "open", "member_state": "open", "per_node": {"type": "any"}, "per_member": {"type": "any"}},
          {"node_state": "open", "member_state": "done", "per_node": {"type": "any"}, "per_member": {"type": "any"}}
        ],
        "pairs": "any", "duplicates": "allowed", "direction": "flat"
      },
      "rules": [
        {
          "left": {"fold": {"function": "sum", "attribute": "price", "type": "amount", "filter": {"kind": {"only": "Line"}, "state": {"one_of": ["open", "done"]}}}},
          "operator": "less_than_or_equal",
          "right": {"node_fact": "total"}
        }
      ]
    }
  ]
}"#;

#[test]
fn correct_a_fold_rule_over_members_with_a_set_of_states_compiles_to_the_node_rule() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let compiled = Definitions::parse(BILL)?.compile(&names, BILL)?;
    let kind = compiled.kinds().first().ok_or_else(|| Failure::missing("the Bill kind", BILL))?;
    let mut body = kind.body();
    let membership = Membership::get(&mut body)?;
    let states = Filter::all().of_kind("Line")?.in_states("open", &["done"])?;
    let fold = Operand::Fold { function: Fold::Sum, attribute: names.attribute("price")?, fact_type: FactType::Amount, filter: states };
    let total = Operand::Fact { holder: Holder::Node, attribute: names.attribute("total")?, fact_type: FactType::Amount };
    let want = Rule::declared(fold, Operator::LessThanOrEqual, total)?;
    let got: Vec<&Rule> = membership.node_rules().each().collect();
    if got == [&want] { Ok(()) } else { Err(Failure::unequal("the node rule of the bill", &[&want], &got)) }
}

const TRANSFER: &str = r#"{
  "kinds": [
    {
      "name": "Pay", "atom": "operation", "access": "open", "state": "", "first": "", "steps": [], "facts": [],
      "operation": {
        "name": "Pay", "grant": "start",
        "parameters": [
          {"name": "payer", "type": {"unit": "Account"}},
          {"name": "price", "type": "amount"}
        ],
        "steps": [
          {"start": {"unit": "sale", "kind": "Sale", "facts": []}},
          {"transfer": {"from": "payer", "to": "sale", "currency": "KRW", "amount": "price"}}
        ],
        "attributes": []
      }
    },
    {
      "name": "Move", "atom": "operation", "access": "open", "state": "", "first": "", "steps": [], "facts": [],
      "operation": {
        "name": "Move", "grant": "transfer",
        "parameters": [
          {"name": "payer", "type": {"unit": "Account"}},
          {"name": "till", "type": {"unit": "Account"}},
          {"name": "price", "type": "amount"}
        ],
        "steps": [{"transfer": {"from": "payer", "to": "till", "currency": "KRW", "amount": "price"}}],
        "attributes": []
      }
    }
  ]
}"#;

#[test]
fn correct_a_transfer_to_a_started_unit_and_a_transfer_only_grant_word_compile() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let pay = operation(TRANSFER, &names, "Pay")?;
    let payer = id::issue();
    let price = FactValue::amount(2_500)?;
    let parts = pay.call_with(&[("price", price)], &[("payer", payer)])?;
    let krw = names.measure("KRW")?;
    let sale = Place::Made { scope: 0, name: String::from("sale") };
    match parts.as_slice() {
        [Part::Start { unit, .. }, Part::Path { measure, from, to, minor }] if unit == "sale" && *measure == krw && *from == Place::Held(payer) && *to == sale && *minor == 2_500 => {}
        other => return Err(Failure::missing("a start and a transfer into the started unit", other)),
    }
    let moving = operation(TRANSFER, &names, "Move")?;
    if moving.grant() != Primitive::Move {
        return Err(Failure::unequal("the grant of a transfer-only operation", &Primitive::Move, &moving.grant()));
    }
    let (till, amount) = (id::issue(), FactValue::amount(7)?);
    let parts = moving.call_with(&[("price", amount)], &[("payer", payer), ("till", till)])?;
    match parts.as_slice() {
        [Part::Path { from, to, .. }] if *from == Place::Held(payer) && *to == Place::Held(till) => Ok(()),
        other => Err(Failure::missing("one transfer between the units handed in", other)),
    }
}
