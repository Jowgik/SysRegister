//! `GET /v1/walls/{wall}/kinds`, the parts of a kind's body the answer first left out: a membership's states, count rules per pair, pair and
//! duplicate rules, direction and node rules; an operation's time guards; an entity's measures and sides. Each is declared by the
//! developer's signed body and read back through the one route.

use crate::setup::{Ask, Client, NOTE, Scene, Server, body, with};
use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use contract::wire::Asked;
use operators::rule::{Operand, Operator, Rule};
use operators::value::Value as RuleValue;
use record::value::{Permit, Sides};
use serde_json::{Value, json};
use test_units::wall::{shown, widest};
use unit::access::Access;
use unit::membership::{Count, Direction, Membership};
use unit::operations::{Bound, Operation as OperationKind, ParameterType};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Version};

const WALLET: &str = "Wallet";
const TIMED: &str = "Timed note";
const PAIRING: &str = "Pairing";

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, String> {
    value.get(name).ok_or_else(|| format!("no {name} in {value:?}"))
}

fn text<'a>(value: &'a Value, name: &str) -> Result<&'a str, String> {
    field(value, name)?.as_str().ok_or_else(|| format!("{name} is no text in {value:?}"))
}

fn list<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, String> {
    field(value, name)?.as_array().ok_or_else(|| format!("{name} is no list in {value:?}"))
}

/// The texts of a list of texts.
fn texts(value: &Value, name: &str) -> Result<Vec<String>, String> {
    list(value, name)?.iter().map(|each| each.as_str().map(String::from).ok_or_else(|| format!("{name} holds a non-text in {value:?}"))).collect()
}

/// A count as `low..high`, the upper bound left empty where the answer leaves it out.
fn bounds(count: &Value) -> Result<String, String> {
    let lowest = field(count, "lowest")?.as_i64().ok_or_else(|| format!("lowest is no number in {count:?}"))?;
    let highest = count.get("highest").map(|most| most.as_i64().ok_or_else(|| format!("highest is no number in {count:?}"))).transpose()?;
    Ok(match highest {
        Some(most) => format!("{lowest}..{most}"),
        None => format!("{lowest}.."),
    })
}

/// The kind of this name an answer lists.
fn named<'a>(answer: &'a Value, name: &str) -> Result<&'a Value, String> {
    list(answer, "kinds")?.iter().find(|kind| kind.get("name").and_then(Value::as_str) == Some(name)).ok_or_else(|| format!("{name} is not listed in {answer:?}"))
}

/// The kinds of `wall`, read by `client`.
fn kinds(server: &Server, client: &Client) -> Result<Value, String> {
    let ask = Ask::of(client.wall, "kinds", Asked::Kinds, client.wall)?;
    Ok(client.get(server, &ask)?.answered("the kinds")?.clone())
}

/// A kind version as a body declares it.
fn declared_kind<B: Body>(version: &Version<B>) -> Value {
    json!({"class": version.class().number(), "name": version.name(), "version": version.version(), "body": version.encoded()})
}

/// A fact declaration of `attribute`, as a body declares it.
fn fact_declared(attribute: Uuid) -> Value {
    json!({"fact": {"attribute": attribute.to_string(), "required": false, "limits": {"type": "text", "shortest": 1, "longest": 40, "format": ["letter", "space"], "choices": "any"}}})
}

/// An act that declares `declarations` and `kind`.
fn declaring(reason: &str, declarations: Vec<Value>, kind: Value) -> Result<Value, String> {
    with(with(body(reason), "declarations", Value::Array(declarations))?, "kinds_declared", json!([kind]))
}

/// The wall of the three kinds whose parts are read: the entity Wallet that declares a measure and its sides, the operation Timed note with
/// a time guard, and the membership Pairing with every rule the developer may declare.
struct Parts {
    server: Server,
    client: Client,
    measure: Uuid,
}

impl Parts {
    fn built() -> Result<Self, String> {
        let server = Server::start()?;
        let project = Client::found_project(&server)?;
        let (state, node_state, measure) = (id::issue(), id::issue(), id::issue());
        let wallet = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|kind| kind.valued(Sides::declare(Permit::Allowed, Permit::Refused)).measuring(measure)).map_err(shown)?;
        let wallet = Shelf::<Entity>::of(project.wall).declared(WALLET, wallet).map_err(shown)?.1;
        let before = FactValue::time(4_102_444_800_000_000).map(RuleValue::fact).map_err(shown)?;
        let guard = Rule::declared(Operand::ActTime, Operator::LessThan, Operand::Constant(before)).map_err(shown)?;
        let start = Bound::start("fresh", WALLET, &[(state, "words")]).map_err(shown)?;
        let timed = OperationKind::declared(&[("words", ParameterType::Fact(FactType::Text))], Operation::Start, vec![start], &[]).and_then(|kind| kind.timed(guard)).map_err(shown)?;
        let timed = Shelf::<OperationKind>::of(project.wall).declared(TIMED, timed).map_err(shown)?.1;
        let pairing = Membership::stating(node_state, Sensitivity::NotSensitive, Access::Closed, &["open", "closed"], &["active", "away"], Direction::Nested)
            .and_then(|stating| stating.rule("open", "active", Count::between(2, 6)?, Count::at_least(1)))
            .and_then(|stating| stating.rule("open", "away", Count::any(), Count::any()))
            .and_then(|stating| stating.rule("closed", "active", Count::at_most(3), Count::any()))
            .and_then(|stating| stating.rule("closed", "away", Count::any(), Count::at_most(2)))
            .and_then(unit::membership::Stating::declared)
            .map(|kind| kind.pairs_once().no_duplicate_nodes())
            .map_err(shown)?;
        let pairing = Shelf::<Membership>::of(project.wall).declared(PAIRING, pairing).map_err(shown)?.1;
        // The project declares the kinds (design.md 4.7: a developer's kinds are held once, in the project); the business wall
        // declares the attributes they name and moves to each, carrying the project's sealed declaring act.
        let _wallet = project.act_body(&server, &declaring("declares the wallet", vec![fact_declared(state), json!({"measure": measure.to_string()})], declared_kind(&wallet))?, Operation::Declare)?.applied("the project's declaration of the wallet kind")?;
        let _timed = project.act_body(&server, &declaring("declares the timed note", Vec::new(), declared_kind(&timed))?, Operation::Declare)?.applied("the project's declaration of the operation kind")?;
        let _pairing = project.act_body(&server, &declaring("declares the pairing", vec![fact_declared(node_state)], declared_kind(&pairing))?, Operation::Declare)?.applied("the project's declaration of the membership kind")?;
        project.seal(&server)?;
        let (agent, wallet_act, timed_act, pairing_act) = (project.declaring(&server, "Agent")?, project.declaring(&server, WALLET)?, project.declaring(&server, TIMED)?, project.declaring(&server, PAIRING)?);
        let client = Client::found_under_project(&server, &project, agent)?;
        let attributes = with(body("declares the attributes the kinds name"), "declarations", json!([fact_declared(state), json!({"measure": measure.to_string()}), fact_declared(node_state)]))?;
        let _attributes = client.act_body(&server, &attributes, Operation::Declare)?.applied("the wall's declaration of the attributes")?;
        let standing = [FactDeclaration::parse(&state.to_string(), &widest(FactType::Text)).map_err(shown)?, FactDeclaration::parse(&node_state.to_string(), &widest(FactType::Text)).map_err(shown)?];
        let _wallet_moved = client.moved(&server, "moves to the wallet", &Carried::moved(client.project, &wallet, wallet_act, &standing).map_err(shown)?)?;
        let _timed_moved = client.moved(&server, "moves to the timed note", &Carried::moved(client.project, &timed, timed_act, &standing).map_err(shown)?)?;
        let _pairing_moved = client.moved(&server, "moves to the pairing", &Carried::moved(client.project, &pairing, pairing_act, &standing).map_err(shown)?)?;
        Ok(Self { server, client, measure })
    }
}

/// The wallet's measure and sides, the timed note's guard and the pairing's every rule are read as the developer declared them.
#[test]
fn correct_the_measures_guards_and_membership_rules_a_developer_declared_are_read_back() -> Result<(), String> {
    let parts = Parts::built()?;
    let answer = kinds(&parts.server, &parts.client)?;
    let value = field(field(named(&answer, WALLET)?, "record")?, "value")?;
    if texts(value, "measures")? != vec![parts.measure.to_string()] || text(value, "owe")? != "allowed" || text(value, "hold")? != "refused" {
        return Err(format!("the wallet's value: want the measure {} that may be owed and not held, got {value:?}", parts.measure));
    }
    let guards = list(field(named(&answer, TIMED)?, "operation")?, "guards")?;
    match guards.as_slice() {
        [guard] if text(guard, "operator")? == "less_than" && text(guard, "left")?.contains("the time of the act") && field(guard, "reads_time")?.as_bool() == Some(true) => {}
        other => return Err(format!("the timed note's guards: want one rule, the act's time before a time, got {other:?}")),
    }
    let node = field(named(&answer, PAIRING)?, "node")?;
    let (node_states, member_states) = (texts(node, "node_states")?, texts(node, "member_states")?);
    if node_states != ["closed", "open"] || member_states != ["active", "away"] || text(node, "pairs")? != "once" || text(node, "duplicates")? != "refused" || text(node, "direction")? != "nested" || text(node, "access")? != "closed" || !list(node, "rules")?.is_empty() {
        return Err(format!("the pairing: want its states, pairs once, duplicates refused, nested and closed, got {node:?}"));
    }
    // Every pair of states has its rule: the counts as the developer gave them, an upper bound left out where there is none.
    let counts: Vec<String> = list(node, "counts")?
        .iter()
        .map(|pair| Ok(format!("{} {} node {} member {}", text(pair, "node_state")?, text(pair, "member_state")?, bounds(field(pair, "per_node")?)?, bounds(field(pair, "per_member")?)?)))
        .collect::<Result<_, String>>()?;
    let wanted = ["closed active node 0..3 member 0..", "closed away node 0.. member 0..2", "open active node 2..6 member 1..", "open away node 0.. member 0.."];
    if counts != wanted {
        return Err(format!("the pairing's counts: want {wanted:?}, got {counts:?}"));
    }
    Ok(())
}

/// The scene's circle shows its one rule with its two sides and its defaults, and an entity that declares no value shows none.
#[test]
fn correct_a_circle_shows_its_count_rule_and_an_entity_without_value_shows_none() -> Result<(), String> {
    let scene = Scene::built()?;
    let answer = kinds(&scene.server, &scene.client)?;
    let node = field(named(&answer, crate::setup::CIRCLE)?, "node")?;
    let counts = list(node, "counts")?;
    let [pair] = counts.as_slice() else {
        return Err(format!("the circle: want one pair of states, got {counts:?}"));
    };
    let sides = |name: &str| -> Result<(i64, Option<i64>), String> {
        let count = field(pair, name)?;
        Ok((field(count, "lowest")?.as_i64().ok_or("lowest is no number")?, count.get("highest").and_then(Value::as_i64)))
    };
    if sides("per_node")? != (1, Some(5)) || sides("per_member")? != (0, Some(3)) || text(node, "pairs")? != "any" || text(node, "duplicates")? != "allowed" || text(node, "direction")? != "flat" {
        return Err(format!("the circle: want 1 to 5 a node, at most 3 a member, any pairs, duplicates allowed, flat, got {node:?}"));
    }
    if field(named(&answer, NOTE)?, "record")?.get("value").is_some() {
        return Err(String::from("the note declares no value and shows one"));
    }
    Ok(())
}

/// The contract shows the new parts in the kinds answer's node, record and operation types.
#[test]
fn compatible_the_contract_shows_the_parts_of_a_kinds_body() -> Result<(), String> {
    let schema = serve::kinds::KindsAnswer::schema();
    let flat = schema.to_string();
    for part in ["node_states", "member_states", "counts", "per_node", "per_member", "duplicates", "direction", "guards", "measures", "owe", "hold"] {
        if !flat.contains(&format!("\"{part}\"")) {
            return Err(format!("the kinds answer's schema names no {part}: {flat}"));
        }
    }
    Ok(())
}
