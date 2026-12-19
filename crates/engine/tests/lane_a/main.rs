//! Lane A checks of the one door of a kind's checks (`Held::checks`), the codes of the refusals it gives and the trigger atom's classes
//! (ADR 0004, faults F1, F3, F4, F6 and F8 of gate 7). No database: each check builds a kind version as an act would carry it and
//! asks the door directly, so each refusal's code is read from the kind itself. Each check has its good case beside its refusal.

use base::id::{self, Uuid};
use unit::records::Describes;
use engine::kind_rules::act_plan::{Acting, Block, Under};
use engine::kind_rules::kinds::{Held, HeldKind, Subject};
use engine::kind_rules::refusal::Rule;
use engine::kind_rules::row::Declaration;
use std::collections::BTreeMap;
use unit::membership::{Count, Direction, Membership, Node};
use unit::records::Sensitivity;
use unit::shelf::{Body, Class, Shelf};
use unit::transactions::{Effect, Transaction};
use unit::triggers::{Call, Origin, Trigger};

fn shown<E: std::fmt::Debug>(failure: E) -> String {
    format!("{failure:?}")
}

/// The kind version `body` as the wall holds it.
fn held<B: Body>(name: &str, body: B) -> Result<Held, String> {
    let wall = id::issue();
    let (_shelf, version) = Shelf::<B>::of(wall).declared(name, body).map_err(shown)?;
    let row = Declaration::of(wall, id::issue(), engine::kind_rules::kinds::Held::stored(version.class().number(), version.name(), version.version(), &version.encoded()).map_err(shown)?);
    Ok(row.held().clone())
}

fn code(result: Result<(), Rule>) -> Result<String, String> {
    match result {
        Ok(()) => Ok(String::from("ok")),
        Err(rule) => Ok(rule.code().to_owned()),
    }
}

fn expect(result: Result<(), Rule>, want: &str, what: &str) -> Result<(), String> {
    let got = code(result)?;
    if got == want { Ok(()) } else { Err(format!("{what}: want {want}, got {got}")) }
}

/// F1: a transaction kind's check runs at the door, with its own code for each way the act breaks it.
#[test]
fn correct_f1_a_transaction_kind_judges_the_act_it_is_part_of() -> Result<(), String> {
    let kind = held("plain", Transaction::allowing(&[Effect::Fact], &[]).map_err(shown)?)?;
    let judge = |reason: &str, effects: &[Effect]| {
        let acting = Acting::of(reason, effects);
        kind.checks(&Subject::Unit { unit: Uuid::nil(), facts: &BTreeMap::new(), began: engine::kind_rules::kinds::Began::Started, acting: &acting }, 0)
    };
    expect(judge("starts", &[Effect::Fact]), "ok", "an act with a part the kind allows")?;
    expect(judge("moves", &[Effect::Value]), "JG1231", "an act with a part the kind does not allow")?;
    expect(judge("", &[Effect::Fact]), "JG500", "an act with no reason")?;
    expect(judge("empty", &[]), "JG1229", "an act with no part")
}

/// F4: a subject a kind has no use for is refused by the door, one code, and no kind is judged by a second route.
#[test]
fn enforced_f4_a_set_of_nodes_is_judged_only_by_a_membership_kind() -> Result<(), String> {
    let kind = held("plain", Transaction::allowing(&[Effect::Fact], &[]).map_err(shown)?)?;
    let block = Block::of(Under::of("plain", 1).map_err(shown)?, BTreeMap::new(), BTreeMap::new());
    expect(kind.checks(&Subject::Nodes(&block), 0), "JG1253", "nodes of a transaction kind")
}

/// F4 and F6 (b): the held nodes of a membership kind are judged at the one door; an exact count is JG1252, a repeated pair JG1233, a
/// repeated set JG1248 and a state the kind does not name JG1208, so no two refusals share a cause.
#[test]
fn correct_f6_each_refusal_of_the_held_nodes_has_its_own_code() -> Result<(), String> {
    let state = id::issue();
    let design = |pairs: bool, sets: bool| -> Result<Held, String> {
        let mut kind = Membership::stating(state, Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["a"], Direction::Flat)
            .map_err(shown)?
            .rule("open", "a", Count::at_most(2), Count::any())
            .map_err(shown)?
            .declared()
            .map_err(shown)?;
        if pairs {
            kind = kind.pairs_once();
        }
        if sets {
            kind = kind.no_duplicate_nodes();
        }
        held("ring", kind)
    };
    let (x, y, z) = (id::issue(), id::issue(), id::issue());
    let node = |state: &str, members: &[Uuid]| members.iter().fold(Node::in_state(state), |node, member| node.with(*member, "a"));
    let ring = Under::of("ring", 1).map_err(shown)?;
    let nodes = |each: &[(Uuid, Node)]| Subject::Nodes(Box::leak(Box::new(Block::of(ring.clone(), each.iter().cloned().collect(), BTreeMap::new()))));
    let (n1, n2) = (id::issue(), id::issue());
    expect(design(false, false)?.checks(&nodes(&[(n1, node("open", &[x, y])), (n2, node("open", &[x, y]))]), 0), "ok", "a pair in two nodes, pairs and sets allowed")?;
    expect(design(true, false)?.checks(&nodes(&[(n1, node("open", &[x, y])), (n2, node("open", &[x, z]))]), 0), "ok", "pair uniqueness, no pair repeats")?;
    expect(design(true, false)?.checks(&nodes(&[(n1, node("open", &[x, y])), (n2, node("open", &[x, y]))]), 0), "JG1233", "a repeated pair")?;
    expect(design(false, true)?.checks(&nodes(&[(n1, node("open", &[x, y])), (n2, node("open", &[x, y]))]), 0), "JG1248", "a repeated set")?;
    expect(design(false, false)?.checks(&nodes(&[(n1, node("open", &[x, y, z]))]), 0), "JG1216", "three members where two is the most")?;
    expect(design(false, false)?.checks(&nodes(&[(n1, node("frozen", &[x]))]), 0), "JG1208", "a node in a state the kind does not name")
}

/// F8: one code names one refusal.
#[test]
fn correct_f8_jg1250_names_the_state_step_only() -> Result<(), String> {
    let (engine_code, unit_code) = (Rule::StateStepNotAllowed.code(), unit::refusal::Refusal::RuleOutsideNode.code());
    if engine_code == "JG1250" && unit_code == "JG1290" { Ok(()) } else { Err(format!("StateStepNotAllowed {engine_code}, RuleOutsideNode {unit_code}")) }
}

/// F3: the trigger atom's one kind, whatever its origin, is a class of the shelf, numbered once, written and read back by the one
/// codec. Before the one trigger kind (founder, 2026-11-19: "yes. one trigger kind. record it") the test held two classes, Scheduled
/// and Reacting, numbered 6 and 7; they are now the origins `Scheduled` and `Reacting` of the class `Trigger`, numbered 6
/// (rulings-needed.md, A2).
#[test]
fn correct_f3_the_trigger_kind_is_a_class_of_the_shelf_and_reads_back_whole_for_every_origin() -> Result<(), String> {
    let attribute = id::issue();
    if Class::Trigger.number() != 6 {
        return Err(String::from("the trigger class is not numbered 6"));
    }
    let call = Call::new("start", 1, attribute, "x", &[("x", attribute)]).map_err(shown)?;
    let origins = [
        Origin::Signed,
        Origin::scheduled("account", unit::triggers::Due::period(4_102_444_800_000_000, 1_000_000).map_err(shown)?, call.clone()).map_err(shown)?,
        Origin::reacting("account", call).map_err(shown)?,
    ];
    let wall = id::issue();
    for origin in origins {
        let kind = Trigger::new(origin.clone()).with(attribute, Sensitivity::NotSensitive).map_err(shown)?;
        let (_shelf, declared) = Shelf::<Trigger>::of(wall).declared("tick", kind).map_err(shown)?;
        let read = Shelf::<Trigger>::restored_from(wall, &[(declared.class().number(), String::from("tick"), 1, declared.encoded())]).map_err(shown)?.in_force("tick").cloned().ok_or_else(|| String::from("the version read back is not in force"))?;
        if read.body() != declared.body() || read.body().origin() != &origin || read.body().mark(attribute) != Some(Sensitivity::NotSensitive) {
            return Err(format!("a trigger kind of the origin {origin:?} did not read back as it was written"));
        }
    }
    // The refusal beside it: a period that leaves no second due time.
    match unit::triggers::Due::period(4_102_444_800_000_000, 0) {
        Err(unit::refusal::Refusal::Unsatisfiable) => Ok(()),
        other => Err(format!("a period of 0: want Unsatisfiable, got {other:?}")),
    }
}
