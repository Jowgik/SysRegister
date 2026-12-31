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
use support::failure::Failure;
use test_units::wall::widest;
use unit::access::Access;
use unit::membership::{Count, Direction, Membership};
use unit::operations::{Bound, Operation as OperationKind, ParameterType};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Version};

const WALLET: &str = "Wallet";
const TIMED: &str = "Timed note";
const PAIRING: &str = "Pairing";
/// The flat kind of the pairing's inner node, declared beside it.
const PAIR: &str = "Pair";

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, Failure> {
    value.get(name).ok_or_else(|| Failure::missing("field", value).within(name))
}

fn text<'a>(value: &'a Value, name: &str) -> Result<&'a str, Failure> {
    field(value, name)?.as_str().ok_or_else(|| Failure::missing("text", value).within(name))
}

fn list<'a>(value: &'a Value, name: &str) -> Result<&'a Vec<Value>, Failure> {
    field(value, name)?.as_array().ok_or_else(|| Failure::missing("list", value).within(name))
}

/// The texts of a list of texts.
fn texts(value: &Value, name: &str) -> Result<Vec<String>, Failure> {
    list(value, name)?.iter().map(|each| each.as_str().map(String::from).ok_or_else(|| Failure::missing("text of an entry", value).within(name))).collect()
}

/// A count as `low..high`, the upper bound left empty where the answer leaves it out.
fn bounds(count: &Value) -> Result<String, Failure> {
    let lowest = field(count, "lowest")?.as_i64().ok_or_else(|| Failure::missing("number of the lowest", count))?;
    let highest = count.get("highest").map(|most| most.as_i64().ok_or_else(|| Failure::missing("number of the highest", count))).transpose()?;
    Ok(match highest {
        Some(most) => format!("{lowest}..{most}"),
        None => format!("{lowest}.."),
    })
}

/// The kind of this name an answer lists.
fn named<'a>(answer: &'a Value, name: &str) -> Result<&'a Value, Failure> {
    list(answer, "kinds")?.iter().find(|kind| kind.get("name").and_then(Value::as_str) == Some(name)).ok_or_else(|| Failure::missing("kind", answer).within(name))
}

/// The kinds of `wall`, read by `client`.
fn kinds(server: &Server, client: &Client) -> Result<Value, Failure> {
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
fn declaring(reason: &str, declarations: Vec<Value>, kind: &Value) -> Result<Value, Failure> {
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
    fn built() -> Result<Self, Failure> {
        let server = Server::start()?;
        let project = Client::found_project(&server)?;
        let (state, node_state, measure) = (id::issue(), id::issue(), id::issue());
        let wallet = Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|kind| kind.valued(Sides::declare(Permit::Allowed, Permit::Refused)).measuring(measure))?;
        let wallet = Shelf::<Entity>::of(project.wall).declared(WALLET, wallet)?.1;
        let before = FactValue::time(4_102_444_800_000_000).map(RuleValue::fact)?;
        let guard = Rule::declared(Operand::ActTime, Operator::LessThan, Operand::Constant(before))?;
        let start = Bound::start("fresh", WALLET, &[(state, "words")])?;
        let timed = OperationKind::declared(&[("words", ParameterType::Fact(FactType::Text))], Operation::Start, vec![start], &[]).and_then(|kind| kind.timed(guard))?;
        let timed = Shelf::<OperationKind>::of(project.wall).declared(TIMED, timed)?.1;
        let pair = Membership::stating(node_state, Sensitivity::NotSensitive, Access::Closed, &["open"], &["active"], Direction::Flat)
            .and_then(|stating| stating.rule("open", "active", Count::any(), Count::any()))
            .and_then(unit::membership::Stating::declared)?;
        let pair = Shelf::<Membership>::of(project.wall).declared(PAIR, pair)?.1;
        let pairing = Membership::stating(node_state, Sensitivity::NotSensitive, Access::Closed, &["open", "closed"], &["active", "away"], Direction::Nested(String::from(PAIR)))
            .and_then(|stating| stating.rule("open", "active", Count::between(2, 6)?, Count::at_least(1)))
            .and_then(|stating| stating.rule("open", "away", Count::any(), Count::any()))
            .and_then(|stating| stating.rule("closed", "active", Count::at_most(3), Count::any()))
            .and_then(|stating| stating.rule("closed", "away", Count::any(), Count::at_most(2)))
            .and_then(unit::membership::Stating::declared)
            .map(|kind| kind.pairs_once().no_duplicate_nodes())?;
        let pairing = Shelf::<Membership>::of(project.wall).declared(PAIRING, pairing)?.1;
        // The project declares the kinds (design.md 4.7: a developer's kinds are held once, in the project); the business wall
        // declares the attributes they name and moves to each, carrying the project's sealed declaring act.
        let _wallet = project.act_body(&server, &declaring("declares the wallet", vec![fact_declared(state), json!({"measure": measure.to_string()})], &declared_kind(&wallet))?, &Operation::Declare)?.applied("the project's declaration of the wallet kind")?;
        let _timed = project.act_body(&server, &declaring("declares the timed note", Vec::new(), &declared_kind(&timed))?, &Operation::Declare)?.applied("the project's declaration of the operation kind")?;
        let _pair = project.act_body(&server, &declaring("declares the pair", vec![fact_declared(node_state)], &declared_kind(&pair))?, &Operation::Declare)?.applied("the project's declaration of the inner membership kind")?;
        let _pairing = project.act_body(&server, &declaring("declares the pairing", Vec::new(), &declared_kind(&pairing))?, &Operation::Declare)?.applied("the project's declaration of the membership kind")?;
        project.seal(&server)?;
        let (agent, wallet_act, timed_act, pair_act, pairing_act) = (project.declaring(&server, "Agent")?, project.declaring(&server, WALLET)?, project.declaring(&server, TIMED)?, project.declaring(&server, PAIR)?, project.declaring(&server, PAIRING)?);
        let client = Client::found_under_project(&server, &project, agent)?;
        let attributes = with(body("declares the attributes the kinds name"), "declarations", json!([fact_declared(state), json!({"measure": measure.to_string()}), fact_declared(node_state)]))?;
        let _attributes = client.act_body(&server, &attributes, &Operation::Declare)?.applied("the wall's declaration of the attributes")?;
        let standing = [FactDeclaration::parse(&state.to_string(), &widest(&FactType::Text))?, FactDeclaration::parse(&node_state.to_string(), &widest(&FactType::Text))?];
        let _wallet_moved = client.moved(&server, "moves to the wallet", &Carried::moved(client.project, &wallet, wallet_act, &standing)?)?;
        let _timed_moved = client.moved(&server, "moves to the timed note", &Carried::moved(client.project, &timed, timed_act, &standing)?)?;
        let _pair_moved = client.moved(&server, "moves to the pair", &Carried::moved(client.project, &pair, pair_act, &standing)?)?;
        let _pairing_moved =client.moved(&server, "moves to the pairing", &Carried::moved(client.project, &pairing, pairing_act, &standing)?)?;
        Ok(Self { server, client, measure })
    }
}

/// The wallet's measure and sides, the timed note's guard and the pairing's every rule are read as the developer declared them.
#[test]
fn correct_the_measures_guards_and_membership_rules_a_developer_declared_are_read_back() -> Result<(), Failure> {
    let parts = Parts::built()?;
    let answer = kinds(&parts.server, &parts.client)?;
    let value = field(field(named(&answer, WALLET)?, "record")?, "value")?;
    if texts(value, "measures")? != vec![parts.measure.to_string()] || text(value, "owe")? != "allowed" || text(value, "hold")? != "refused" {
        return Err(Failure::unequal("the wallet's measure, that may be owed and not held", &parts.measure, value));
    }
    let guards = list(field(named(&answer, TIMED)?, "operation")?, "guards")?;
    match guards.as_slice() {
        [guard] if text(guard, "operator")? == "less_than" && text(guard, "left")?.contains("the time of the act") && field(guard, "reads_time")?.as_bool() == Some(true) => {}
        other => return Err(Failure::unequal("the timed note's guards", "one rule, the act's time before a time", &other)),
    }
    let node = field(named(&answer, PAIRING)?, "node")?;
    let (node_states, member_states) = (texts(node, "node_states")?, texts(node, "member_states")?);
    if node_states != ["closed", "open"] || member_states != ["active", "away"] || text(node, "pairs")? != "once" || text(node, "duplicates")? != "refused" || text(node, "direction")? != "nested" || text(node, "inner")? != PAIR || text(node, "access")? != "closed" || !list(node, "rules")?.is_empty() {
        return Err(Failure::unequal("the pairing", "its states, pairs once, duplicates refused, nested in the pair and closed", node));
    }
    // Every pair of states has its rule: the counts as the developer gave them, an upper bound left out where there is none.
    let counts: Vec<String> = list(node, "counts")?
        .iter()
        .map(|pair| Ok(format!("{} {} node {} member {}", text(pair, "node_state")?, text(pair, "member_state")?, bounds(field(pair, "per_node")?)?, bounds(field(pair, "per_member")?)?)))
        .collect::<Result<_, Failure>>()?;
    let wanted = ["closed active node 0..3 member 0..", "closed away node 0.. member 0..2", "open active node 2..6 member 1..", "open away node 0.. member 0.."];
    if counts != wanted {
        return Err(Failure::unequal("the pairing's counts", &wanted, &counts));
    }
    Ok(())
}

/// The scene's circle shows its one rule with its two sides and its defaults, and an entity that declares no value shows none.
#[test]
fn correct_a_circle_shows_its_count_rule_and_an_entity_without_value_shows_none() -> Result<(), Failure> {
    let scene = Scene::built()?;
    let answer = kinds(&scene.server, &scene.client)?;
    let node = field(named(&answer, crate::setup::CIRCLE)?, "node")?;
    let counts = list(node, "counts")?;
    let [pair] = counts.as_slice() else {
        return Err(Failure::missing("one pair of the circle's states", &counts));
    };
    let sides = |name: &str| -> Result<(i64, Option<i64>), Failure> {
        let count = field(pair, name)?;
        Ok((field(count, "lowest")?.as_i64().ok_or_else(|| Failure::missing("number of the lowest", count))?, count.get("highest").and_then(Value::as_i64)))
    };
    if sides("per_node")? != (1, Some(5)) || sides("per_member")? != (0, Some(3)) || text(node, "pairs")? != "any" || text(node, "duplicates")? != "allowed" || text(node, "direction")? != "flat" {
        return Err(Failure::unequal("the circle", "1 to 5 a node, at most 3 a member, any pairs, duplicates allowed, flat", node));
    }
    if field(named(&answer, NOTE)?, "record")?.get("value").is_some() {
        return Err(Failure::unequal("the value of a note that declares none", "none", "one"));
    }
    Ok(())
}

/// The contract shows the new parts in the kinds answer's node, record and operation types.
#[test]
fn compatible_the_contract_shows_the_parts_of_a_kinds_body() -> Result<(), Failure> {
    let schema = serve::kinds::KindsAnswer::schema();
    let flat = schema.to_string();
    for part in ["node_states", "member_states", "counts", "per_node", "per_member", "duplicates", "direction", "guards", "measures", "owe", "hold"] {
        if !flat.contains(&format!("\"{part}\"")) {
            return Err(Failure::missing("part of the kinds answer's schema", &flat).within(&part));
        }
    }
    Ok(())
}
