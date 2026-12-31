//! The rules a membership kind declares over its node in the definitions file (ADR 0020, decision 1; docs/handover/2026-12-28-dev-list.md,
//! rule 4): a class holds at most its own `spots` confirmed bookings. The file's rule is the node rule the unit crate's door makes, and the
//! kind read back judges a node by it. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base::fact::{Fact, FactType, FactValue};
use base::id;
use contract::definitions::{Definitions, Fault, Refused};
use contract::names::Names;
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::{Filter, Holder, NodeMember, Operand, Operator, Rule};
use support::failure::Failure;
use unit::membership::Membership;
use unit::refusal::Refusal;
use unit::shelf::Body;

/// The class kind: a node of bookings and guests with the fact `spots`, whose one rule holds its confirmed bookings to that fact.
const CLASS: &str = r#"{
  "kinds": [
    {
      "name": "Class",
      "atom": "membership",
      "access": "open",
      "state": "class_state",
      "first": "open",
      "steps": [],
      "facts": [
        {"name": "class_state", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 8, "format": ["letter"], "choices": "any"}},
        {"name": "spots", "sensitive": false, "required": true, "limits": {"type": "number", "least": 1, "most": 30}}
      ],
      "membership": {
        "node_states": ["open"],
        "member_states": ["requested", "confirmed"],
        "member_kinds": ["Booking", "Guest"],
        "counts": [
          {"node_state": "open", "member_state": "requested", "per_node": {"type": "any"}, "per_member": {"type": "any"}},
          {"node_state": "open", "member_state": "confirmed", "per_node": {"type": "any"}, "per_member": {"type": "any"}}
        ],
        "pairs": "any",
        "duplicates": "allowed",
        "direction": "flat"
      },
      "rules": [
        {
          "left": {"count": {"kind": {"only": "Booking"}, "state": {"only": "confirmed"}}},
          "operator": "less_than_or_equal",
          "right": {"node_fact": "spots"}
        }
      ]
    }
  ]
}"#;

/// The membership kind `text` declares, read back from the body the file makes, with `names` its naming.
fn class(text: &str, names: &Names) -> Result<Membership, Failure> {
    let compiled = Definitions::parse(text)?.compile(names, text)?;
    let kind = compiled.kinds().first().ok_or_else(|| Failure::missing("a compiled kind", text))?;
    let mut body = kind.body();
    Ok(Membership::get(&mut body)?)
}

/// The refusal of `text`, read and compiled.
fn refused(text: &str) -> Result<Refused, Failure> {
    let made = Definitions::parse(text).and_then(|parsed| parsed.compile(&Names::of(id::issue()), text));
    made.err().ok_or_else(|| Failure::missing("a refusal of the file", text))
}

/// `CLASS` with `was` written as `now`.
fn written(was: &str, now: &str) -> Result<String, Failure> {
    if CLASS.contains(was) { Ok(CLASS.replacen(was, now, 1)) } else { Err(Failure::missing("the text to write otherwise", was)) }
}

/// The rule made in Rust: the count of the members of kind Booking in state confirmed is at most the node's `spots`.
fn by_hand(spots: base::id::Uuid) -> Result<Rule, Refusal> {
    let confirmed = Filter::all().of_kind("Booking")?.in_state("confirmed")?;
    Ok(Rule::declared(Operand::Count(confirmed), Operator::LessThanOrEqual, Operand::Fact { holder: Holder::Node, attribute: spots, fact_type: FactType::Number })?)
}

/// The file's rule is the node rule the same rule made in Rust is, and the kind holds no other.
#[test]
fn correct_a_count_held_to_a_fact_of_the_node_compiles_to_that_node_rule() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let kind = class(CLASS, &names)?;
    let want = by_hand(names.attribute("spots")?)?;
    let got: Vec<&Rule> = kind.node_rules().each().collect();
    if got == [&want] { Ok(()) } else { Err(Failure::unequal("the node rules of the class", &[&want], &got)) }
}

/// A class of one spot holds one confirmed booking beside a requested one and a confirmed guest, and refuses a second confirmed booking:
/// the kind, the state and the node fact are each read.
#[test]
fn enforced_the_kind_read_back_refuses_a_confirmed_booking_past_the_spots_of_the_class() -> Result<(), Failure> {
    let names = Names::of(id::issue());
    let kind = class(CLASS, &names)?;
    let spots = |held: i64| -> Result<[Fact; 1], Failure> { Ok([Fact::of(names.attribute("spots")?, FactValue::number(held))]) };
    let member = |of: &'static str, state: &'static str| NodeMember::of(id::issue(), of, state, &[]);
    let within = [member("Booking", "confirmed"), member("Booking", "requested"), member("Guest", "confirmed")];
    let past = [member("Booking", "confirmed"), member("Booking", "confirmed")];
    let node = id::issue();
    let got = (kind.judged(node, &spots(1)?, &within, 1_000), kind.judged(node, &spots(1)?, &past, 1_000), kind.judged(node, &spots(2)?, &past, 1_000));
    let want = (Ok(()), Err(Refusal::Operator(OperatorRefusal::MustBeLessOrEqual)), Ok(()));
    if got == want { Ok(()) } else { Err(Failure::unequal("one spot within, one spot past, two spots", &want, &got)) }
}

/// A filter that names any kind and any state counts every member.
#[test]
fn correct_a_filter_of_any_kind_and_any_state_takes_every_member() -> Result<(), Failure> {
    let text = written(r#"{"kind": {"only": "Booking"}, "state": {"only": "confirmed"}}"#, r#"{"kind": "any", "state": "any"}"#)?;
    let kind = class(&text, &Names::of(id::issue()))?;
    let got: Vec<Operand> = kind.node_rules().each().map(|rule| rule.left().clone()).collect();
    let want = [Operand::Count(Filter::all())];
    if got == want { Ok(()) } else { Err(Failure::unequal("the left side of the rule", &want, &got)) }
}

/// A word that is no operand, no kind condition and no state condition, and a filter that leaves its state out, are each refused as every
/// unknown word and missing field of the file is: `ShapeWrong` (JG1541), the word or the field named.
#[test]
fn enforced_an_unknown_operand_or_filter_word_is_refused_jg1541() -> Result<(), Failure> {
    let cases = [
        (r#"{"node_fact": "spots"}"#, r#"{"node_total": "spots"}"#, "node_total"),
        (r#""kind": {"only": "Booking"}"#, r#""kind": {"except": "Booking"}"#, "except"),
        (r#""state": {"only": "confirmed"}"#, r#""state": {"beside": "confirmed"}"#, "beside"),
        (r#", "state": {"only": "confirmed"}"#, "", "state"),
    ];
    for (was, now, named) in cases {
        let refused = refused(&written(was, now)?)?;
        if refused.fault() != Fault::ShapeWrong || refused.code() != "JG1541" || !refused.field().contains(named) {
            return Err(Failure::unequal("the fault, its code and the word it names", &(Fault::ShapeWrong, "JG1541", named), &refused));
        }
    }
    Ok(())
}

/// A rule of a node that reads a fact the kind does not list, and one that reads a unit's fact, are each refused with the code of the door
/// that refuses them.
#[test]
fn enforced_a_node_rule_over_an_unlisted_fact_or_a_units_fact_is_refused() -> Result<(), Failure> {
    let cases = [(r#"{"node_fact": "seats"}"#, Fault::RuleFactUnknown, "JG1591"), (r#"{"fact": "spots"}"#, Fault::Kind(Refusal::RuleOutsideNode), "JG1290")];
    for (right, fault, code) in cases {
        let refused = refused(&written(r#"{"node_fact": "spots"}"#, right)?)?;
        if refused.fault() != fault || refused.code() != code {
            return Err(Failure::unequal("the fault and its code", &(&fault, code), &refused));
        }
    }
    Ok(())
}
