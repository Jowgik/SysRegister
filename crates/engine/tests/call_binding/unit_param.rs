//! The unit parameter of an operation (founder, 2026-11-19, atoms-and-units: "yes. build it and run the bars"): an operation declares a
//! parameter typed by a unit kind (`buyer: customer`); the caller hands in the id of an existing unit; the writer checks that the unit
//! is in its wall, is of the kind declared (read from the unit's start row only) and is acted for by the call's agent, and holds the id
//! in the stored command; no fact holds it. The sale of the founder's example, `buy(price, note, opened, buyer: customer)`: start the sale
//! unit stating the price and the note, start the shop, join the sale and the buyer in a "purchase" node, move the price from the buyer
//! to the shop. Each check is named by its bar (docs/design/core-rules.md); bar 12 (compatibility) is N/A before a first release; bar 13
//! (mutant) and bar 15 (privacy) are out by the founder's word. No assert macro (clippy.toml): each check returns `Result<(), String>`.

use crate::common::{self, World, applied, denied, ok, refused, rows, run, shown, trigger_of, triggers};
use crate::replay::{same_in_order, swapped_differs};
use crate::scene::{PRICE, SALE_UNIT, SHOP_UNIT, Scene, entity_for as entity, ledger_for as ledger, p99, per_second};
use action::operation::Operation as Primitive;
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Command, FactAsk, Starting};
use engine::grant::Call;
use engine::kind_rules::refusal::Rule;
use engine::outcome::Outcome;
use node::member::Member;
use node::refusal::Refusal as NodeRefusal;
use record::fact::{FactRow, Stance};
use record::start::Start;
use record::value::{Permit, Sides};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;
use trigger::key::{KeyNamed, OriginKey};
use unit::operations::{Operation, ParameterType, Bound};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::Body;
pub(crate) use fixture::shared::{not_yours};
use fixture::carry::Project;

/// The unit kind a buyer is: it may owe and hold gold.
const CUSTOMER: &str = "customer";
/// The unit kind of a buyer that may hold gold and never owe it.
const HELD_CUSTOMER: &str = "held customer";
/// The node kind a purchase begins.
const PURCHASE: &str = "purchase";

fn unknown() -> Cause {
    Cause::of_record(record::refusal::Refusal::UnitUnknown)
}

fn wrong_kind() -> Cause {
    Cause::Kind(Rule::UnitArgumentWrongKind)
}

fn argument(why: KindRefusal) -> Cause {
    Cause::Kind(Rule::Unit(why))
}

/// The operation `buy`: the sale of the founder's example. `buyer` is the parameter of a unit of the kind `buyers`.
fn buy_kind(scene: &Scene, buyers: &str) -> Result<Operation, String> {
    let (state, gold) = (scene.world.attribute, scene.world.measure);
    let steps = vec![
        Bound::start("sale", SALE_UNIT, &[(scene.names.price, "price"), (scene.names.note, "note")]).map_err(shown)?,
        Bound::start("shop", SHOP_UNIT, &[]).map_err(shown)?,
        Bound::join_named("purchase", PURCHASE, "sale", &["buyer"], &[(state, "opened")]).map_err(shown)?,
        Bound::path(gold, "price", "buyer", "shop").map_err(shown)?,
    ];
    let parameters = [("price", ParameterType::Fact(FactType::Amount)), ("note", ParameterType::Fact(FactType::Text)), ("opened", ParameterType::Fact(FactType::Text)), ("buyer", ParameterType::Unit(buyers.to_owned()))];
    Operation::declared(&parameters, Primitive::Move, steps, &[]).map_err(shown)
}

/// The operation `visit`: a sale unit and a purchase node of it and the buyer, no path, so the buyer is only joined.
fn visit_kind(scene: &Scene) -> Result<Operation, String> {
    let state = scene.world.attribute;
    let steps = vec![Bound::start("sale", SALE_UNIT, &[(scene.names.note, "note")]).map_err(shown)?, Bound::join(PURCHASE, "sale", &["buyer"], &[(state, "opened")]).map_err(shown)?];
    let parameters = [("note", ParameterType::Fact(FactType::Text)), ("opened", ParameterType::Fact(FactType::Text)), ("buyer", ParameterType::Unit(CUSTOMER.to_owned()))];
    Operation::declared(&parameters, Primitive::Join, steps, &[]).map_err(shown)
}

/// The operation `rename`: the buyer states the note given (`unrename` takes it back).
fn rename_kind(scene: &Scene, retracting: bool) -> Result<Operation, String> {
    let facts = [(scene.names.note, "note")];
    let step = if retracting { Bound::retract("buyer", &facts) } else { Bound::state("buyer", &facts) }.map_err(shown)?;
    let grant = if retracting { Primitive::Retract } else { Primitive::State };
    Operation::declared(&[("note", ParameterType::Fact(FactType::Text)), ("buyer", ParameterType::Unit(CUSTOMER.to_owned()))], grant, vec![step], &[]).map_err(shown)
}

/// The operation `leave`: a sale, a purchase node of it and the buyer, and the buyer leaves the node in the same act.
fn leave_kind(scene: &Scene) -> Result<Operation, String> {
    let state = scene.world.attribute;
    let steps = vec![
        Bound::start("sale", SALE_UNIT, &[(scene.names.note, "note")]).map_err(shown)?,
        Bound::join_named("purchase", PURCHASE, "sale", &["buyer"], &[(state, "opened")]).map_err(shown)?,
        Bound::leave("buyer", "purchase").map_err(shown)?,
    ];
    let parameters = [("note", ParameterType::Fact(FactType::Text)), ("opened", ParameterType::Fact(FactType::Text)), ("buyer", ParameterType::Unit(CUSTOMER.to_owned()))];
    Operation::declared(&parameters, Primitive::Leave, steps, &[]).map_err(shown)
}

/// The sides of a buyer that may owe and hold, and of one that may hold and never owe.
fn sides(owing: bool) -> Sides {
    Sides::declare(if owing { Permit::Allowed } else { Permit::Refused }, Permit::Allowed)
}

/// A business wall that holds the kinds of the sale and the kinds of a buyer, each declared and moved to.
async fn buying() -> Result<Scene, String> {
    let scene = Scene::selling().await?;
    let (state, gold) = (scene.world.attribute, scene.world.measure);
    let _customer = scene.hold(CUSTOMER, entity(state, &scene.names, gold, sides(true))?).await?;
    let _held = scene.hold(HELD_CUSTOMER, entity(state, &scene.names, gold, sides(false))?).await?;
    let _purchase = scene.hold(PURCHASE, ledger(state)?).await?;
    let _buy = scene.hold("buy", buy_kind(&scene, CUSTOMER)?).await?;
    let _buy_held = scene.hold("buy held", buy_kind(&scene, HELD_CUSTOMER)?).await?;
    let _visit = scene.hold("visit", visit_kind(&scene)?).await?;
    let _rename = scene.hold("rename", rename_kind(&scene, false)?).await?;
    let _unrename = scene.hold("unrename", rename_kind(&scene, true)?).await?;
    let _leave = scene.hold("leave", leave_kind(&scene)?).await?;
    Ok(scene)
}

/// The commands by which a bare wall moves to the kinds the replay needs, in order (a replay starts from a bare wall).
async fn moves(scene: &Scene) -> Result<Vec<Command>, String> {
    let (state, gold) = (scene.world.attribute, scene.world.measure);
    let mut list = crate::scene::kinds_of(scene).await?;
    let customers = scene.version_of(CUSTOMER, entity(state, &scene.names, gold, sides(true))?)?;
    let purchases = scene.version_of(PURCHASE, ledger(state)?)?;
    let buy = scene.version_of("buy", buy_kind(scene, CUSTOMER)?)?;
    scene.declare(&customers).await?;
    scene.declare(&purchases).await?;
    scene.declare(&buy).await?;
    list.push(scene.moving(&customers)?);
    list.push(scene.moving(&purchases)?);
    list.push(scene.moving(&buy)?);
    Ok(list)
}

/// A unit of the kind `kind` for the business wall, with the command that starts it, by the first agent.
fn customer(scene: &Scene, kind: &str, owing: bool) -> Result<(Starting, Command), String> {
    let started = scene.unit_start(kind, sides(owing))?.stating(FactAsk::new(scene.world.attribute, FactValue::text("active").map_err(shown)?, Stance::Assert));
    let command = scene.world.command("starts a customer", Vec::new())?.starting(started.clone());
    Ok((started, command))
}

/// A customer started by the first agent, applied; its id.
async fn started(scene: &Scene) -> Result<Uuid, String> {
    let (starting, command) = customer(scene, CUSTOMER, true)?;
    ok(scene.writer.apply(command).await, "a customer is started")?;
    Ok(starting.unit())
}

/// The call of `buy` at `price` with `buyer` handed in as the unit of its parameter.
fn buys(scene: &Scene, price: i64, buyer: Uuid) -> Result<Call, String> {
    handing(scene, "buy", Primitive::Move, &Scene::arguments(price)?, &[("buyer", buyer)])
}

/// A call of `kind` (version 1) with `arguments` and the units handed in.
fn handing(scene: &Scene, kind: &str, grant: Primitive, arguments: &[(&str, FactValue)], units: &[(&str, Uuid)]) -> Result<Call, String> {
    Call::handing(scene.world.received()?, String::from("buys"), kind, 1, grant, arguments, units).map_err(shown)
}

/// The arguments `note` and `opened` of a call that has no price.
fn note_arguments() -> Result<Vec<(&'static str, FactValue)>, String> {
    Ok(vec![("note", FactValue::text("a note").map_err(shown)?), ("opened", FactValue::text("open").map_err(shown)?)])
}

/// The start rows of the transaction `tx`, as (unit, kind), sorted.
async fn started_in(scene: &Scene, tx: Uuid) -> Result<Vec<(Uuid, String)>, String> {
    let mut found: Vec<(Uuid, String)> = scene.held_starts().await?.iter().filter(|row| row.tx() == tx).map(|row| (row.unit(), row.under().name().to_owned())).collect();
    found.sort();
    Ok(found)
}

/// The unit the transaction `tx` started under the kind `kind`.
async fn unit_of(scene: &Scene, tx: Uuid, kind: &str) -> Result<Uuid, String> {
    started_in(scene, tx).await?.into_iter().find(|(_unit, under)| under == kind).map(|(unit, _under)| unit).ok_or_else(|| format!("the call started no unit of {kind}"))
}

/// The membership rows of the wall, read back.
async fn memberships(scene: &Scene) -> Result<Vec<node::change::Change<Read>>, String> {
    rows(&scene.lane.walls, &scene.writer, store::node::change::Column::Table).await
}

/// The fact rows of the wall, read back.
async fn facts(scene: &Scene) -> Result<Vec<FactRow<Read>>, String> {
    rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await
}

/// The path rows of the wall, read back.
async fn paths(scene: &Scene) -> Result<Vec<transaction::path::Row<'_, Read>>, String> {
    rows(&scene.lane.walls, &scene.writer, store::transaction::path::Column::Table).await
}

/// The stored command of the transaction `tx`, as text.
async fn stored(scene: &Scene, tx: Uuid) -> Result<String, String> {
    let all: Vec<engine::recorded::row::CommandRow<Read>> = rows(&scene.lane.walls, &scene.writer, engine::recorded::row::CommandColumn::Table).await?;
    let row = all.iter().find(|row| row.tx() == tx).ok_or_else(|| String::from("the call has no stored command"))?;
    Ok(format!("{:?}", row.command().map_err(shown)?))
}

/// An agent of the wall that is not the first: its unit, and the id and secret of its own key.
struct Other {
    unit: Starting,
    key: Uuid,
    secret: Vec<u8>,
}

impl Other {
    /// The key of this agent, naming it.
    fn keyed(&self, world: &World) -> Result<OriginKey, String> {
        let agent = self.unit.unit();
        OriginKey::new(|named| match named { KeyNamed::Origin => world.origin, KeyNamed::Id => self.key, KeyNamed::Agent => agent }, &self.secret).map_err(shown)
    }

    /// A command signed by this agent's key, naming this agent.
    fn command(&self, world: &World, reason: &str) -> Result<Command, String> {
        let mut acting = world.clone();
        acting.agent = self.unit.unit();
        Command::new(acting.received_with(self.keyed(world)?)?, String::from(reason), Vec::new()).map_err(shown)
    }
}

/// The grant node the founding act began for `operation`.
async fn grant_node(scene: &Scene, operation: Primitive) -> Result<node::Header<Read>, String> {
    let grants: Vec<engine::grant::Row<Read>> = rows(&scene.lane.walls, &scene.writer, store::grant::Column::Table).await?;
    let granted = grants.into_iter().find(|row| row.operation() == operation).ok_or_else(|| format!("no grant node for {operation:?}"))?;
    let nodes: Vec<node::Header<Read>> = rows(&scene.lane.walls, &scene.writer, store::node::Column::Table).await?;
    nodes.into_iter().find(|node| node.id() == granted.node()).ok_or_else(|| String::from("the grant node has no node row"))
}

/// A second agent of the wall: started, keyed and granted Start by the first agent.
async fn second_agent(scene: &Scene) -> Result<Other, String> {
    let unit = Starting::of_version(&scene.world.agent_kind()?).map_err(shown)?.stating(FactAsk::new(scene.world.attribute, FactValue::text("active").map_err(shown)?, Stance::Assert));
    let other = Other { unit, key: id::issue(), secret: id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect() };
    ok(scene.writer.apply(scene.world.command("starts a second agent", Vec::new())?.starting(other.unit.clone())).await, "the second agent is started")?;
    ok(scene.writer.apply(scene.world.command("the second agent's key", Vec::new())?.beginning_key(other.keyed(&scene.world)?.public())).await, "the second agent's key is begun")?;
    let node = grant_node(scene, Primitive::Start).await?;
    ok(scene.writer.apply(scene.world.command("grants the second agent Start", Vec::new())?.joining(&other.unit, &node)).await, "the second agent is granted Start")?;
    Ok(other)
}

/// A customer the second agent started: another agent's unit; its id.
async fn others_customer(scene: &Scene, other: &Other) -> Result<Uuid, String> {
    let starting = scene.unit_start(CUSTOMER, sides(true))?.stating(FactAsk::new(scene.world.attribute, FactValue::text("active").map_err(shown)?, Stance::Assert));
    ok(scene.writer.apply(other.command(&scene.world, "the second agent starts a customer")?.starting(starting.clone())).await, "the second agent starts a customer")?;
    Ok(starting.unit())
}

#[test]
fn immutable_a_call_with_a_unit_argument_changes_no_row_of_the_unit_a_refused_one_writes_none_and_no_fact_holds_the_id() -> Result<(), String> {
    run(async {
        let scene = buying().await?;
        let buyer = started(&scene).await?;
        let start_tx = scene.held_starts().await?.iter().find(|row| row.unit() == buyer).map(Start::tx).ok_or_else(|| String::from("no start row of the buyer"))?;
        let before = common::image(&scene.lane.walls, &scene.writer).await?;
        let done = applied(scene.writer.apply(buys(&scene, PRICE, buyer)?).await, "a purchase")?;
        let after = common::image(&scene.lane.walls, &scene.writer).await?;
        let kept = |was: &[String], now: &[String]| was.iter().all(|row| now.contains(row));
        println!("[immutable] after a purchase every unit, version and fact row of before is kept: {} {} {}", kept(&before.units, &after.units), kept(&before.versions, &after.versions), kept(&before.facts, &after.facts));
        if !(kept(&before.units, &after.units) && kept(&before.versions, &after.versions) && kept(&before.facts, &after.facts) && kept(&before.holdings, &after.holdings)) {
            return Err(String::from("a purchase changed a row that was there"));
        }
        let held = facts(&scene).await?;
        let own = held.iter().filter(|row| row.unit() == buyer).count();
        let later = held.iter().filter(|row| row.unit() == buyer && row.tx() != start_tx).count();
        let names_it = held.iter().any(|row| row.value().encode() == buyer.as_bytes() || row.value().encode() == buyer.to_string().as_bytes());
        println!("[immutable] the buyer has {own} fact rows, {later} of them after its start; a fact row names its id: {names_it}");
        if names_it || later != 0 {
            return Err(String::from("a fact names the buyer, or the purchase stated a fact on the buyer"));
        }
        let shop = unit_of(&scene, done.transaction(), SHOP_UNIT).await?;
        denied(scene.writer.apply(buys(&scene, PRICE, shop)?).await, wrong_kind(), "a unit of another kind")?;
        let unchanged = common::image(&scene.lane.walls, &scene.writer).await?;
        if after.units != unchanged.units || after.versions != unchanged.versions || after.facts != unchanged.facts || after.holdings != unchanged.holdings || after.paths != unchanged.paths {
            return Err(String::from("a refused call wrote a row"));
        }
        let clean = scene.findings(&scene.writer).await?;
        let touched = scene.forge_holding(buyer, 1).await?;
        let found = scene.findings(&scene.writer).await?;
        println!("[immutable] the buyer's holding changed around the engine: {touched} rows, findings {clean} before and {found} after");
        if clean == 0 && touched > 0 && found > clean { Ok(()) } else { Err(format!("findings {clean} before, {found} after, {touched} rows changed")) }
    })
}

#[test]
fn deterministic_a_call_with_a_unit_argument_replays_to_the_same_rows_reading_the_same_id_from_its_stored_command_and_a_swapped_order_differs() -> Result<(), String> {
    run(async {
        let scene = Scene::bare().await?;
        let (starting, start) = customer(&scene, CUSTOMER, true)?;
        let mut list: Vec<Command> = vec![scene.setup()?.into()];
        list.extend(moves(&scene).await?);
        list.push(start);
        list.push(buys(&scene, PRICE, starting.unit())?.into());
        list.push(buys(&scene, 70, starting.unit())?.into());
        list.push(buys(&scene, 5, Uuid::nil())?.into());
        list.push(buys(&scene, 3, starting.unit())?.into());
        let (ran, done) = same_in_order(&scene, &list).await?;
        println!("[deterministic] replayed {ran} acts, {done} applied and {} refused, 0 differences in outcomes and rows", ran.saturating_sub(done));
        if ran != 14 || done != 13 {
            return Err(format!("{done} of {ran} acts applied, want 13 of 14: the call of the nil unit is the one refused"));
        }
        let other = Scene::bare().await?;
        let mut swapped: Vec<Command> = vec![other.setup()?.into()];
        swapped.extend(moves(&other).await?);
        let (second, begin) = customer(&other, CUSTOMER, true)?;
        swapped.push(begin);
        swapped.push(buys(&other, PRICE, second.unit())?.into());
        let last = swapped.len().saturating_sub(1);
        swapped_differs(&other, &swapped, last.saturating_sub(1), last).await?;
        // The id is read from the stored command: the stored call names the same unit it was sent with.
        let first = buying().await?;
        let id = started(&first).await?;
        let applied_call = applied(first.writer.apply(buys(&first, PRICE, id)?).await, "a purchase")?;
        let text = stored(&first, applied_call.transaction()).await?;
        println!("[deterministic] the stored command holds the buyer's id: {}", text.contains(&id.to_string()));
        if text.contains(&id.to_string()) { Ok(()) } else { Err(String::from("the stored command does not hold the unit argument")) }
    })
}

#[test]
fn ssot_the_kind_of_a_unit_argument_is_read_from_its_start_row_only_the_declaration_names_the_kind_once_and_the_stored_command_holds_the_id_once() -> Result<(), String> {
    run(async {
        let scene = buying().await?;
        // A unit of the kind `shop unit` states the same attributes, the same state and holds the same sides as a customer: only its start row differs.
        let done = applied(scene.writer.apply(buys(&scene, PRICE, started(&scene).await?)?).await, "a purchase")?;
        let shop = unit_of(&scene, done.transaction(), SHOP_UNIT).await?;
        let sale = unit_of(&scene, done.transaction(), SALE_UNIT).await?;
        denied(scene.writer.apply(buys(&scene, PRICE, shop)?).await, wrong_kind(), "a shop unit, which states what a customer states")?;
        denied(scene.writer.apply(buys(&scene, PRICE, sale)?).await, wrong_kind(), "a sale unit")?;
        let start = scene.held_starts().await?.into_iter().find(|row| row.unit() == shop).ok_or_else(|| String::from("no start row of the shop"))?;
        println!("[ssot] the shop's start row holds the kind {:?}, which is all the check read", start.under().name());
        let body = buy_kind(&scene, CUSTOMER)?;
        let mut out = Vec::new();
        body.put(&mut out);
        let mut input = out.as_slice();
        let back = Operation::get(&mut input).map_err(shown)?;
        println!("[ssot] the declaration names the buyer's kind once: {:?}; stored and read back it is the same kind: {}", back.unit_parameters().collect::<Vec<_>>(), back == body);
        if back != body || back.unit_parameters().collect::<Vec<_>>() != [("buyer", CUSTOMER)] {
            return Err(String::from("the unit parameter is not held once in the kind's stored body"));
        }
        let buyer = started(&scene).await?;
        let second = applied(scene.writer.apply(buys(&scene, PRICE, buyer)?).await, "another purchase")?;
        let text = stored(&scene, second.transaction()).await?;
        let times = text.matches(&buyer.to_string()).count();
        println!("[ssot] the stored command holds the buyer's id {times} time(s), in the call, and holds no start and no path");
        if times == 1 && text.contains("starts: []") && text.contains("moves: []") { Ok(()) } else { Err(format!("the stored command holds the id {times} times or holds a change set")) }
    })
}

#[test]
fn connected_the_sale_relates_to_the_buyer_through_the_node_the_steps_join_the_path_runs_from_the_buyer_and_no_fact_relates_them() -> Result<(), String> {
    run(async {
        let scene = buying().await?;
        let buyer = started(&scene).await?;
        let done = applied(scene.writer.apply(buys(&scene, PRICE, buyer)?).await, "a purchase")?;
        let tx = done.transaction();
        let (sale, shop) = (unit_of(&scene, tx, SALE_UNIT).await?, unit_of(&scene, tx, SHOP_UNIT).await?);
        let held = memberships(&scene).await?;
        let joined: Vec<&node::change::Change<Read>> = held.iter().filter(|row| row.transaction() == tx).collect();
        let nodes: BTreeSet<Uuid> = joined.iter().map(|row| row.node()).collect();
        let members: BTreeSet<Member> = joined.iter().map(|row| row.member()).collect();
        println!("[connected] {} membership rows in the purchase, {} node, members {members:?}", joined.len(), nodes.len());
        if joined.len() != 2 || nodes.len() != 1 || members != BTreeSet::from([Member::Record(sale), Member::Record(buyer)]) {
            return Err(String::from("the sale and the buyer are not the two members of the one node the call began"));
        }
        let moved = paths(&scene).await?;
        let own: Vec<&transaction::path::Row<Read>> = moved.iter().filter(|row| row.transaction() == tx).collect();
        if own.len() != 1 || own.iter().any(|row| row.path().from() != buyer || row.path().to() != shop || row.path().amount() != PRICE) {
            return Err(String::from("the path does not run from the buyer to the shop by the price"));
        }
        let related = facts(&scene).await?.iter().any(|row| row.value().encode() == buyer.as_bytes() || row.value().encode() == buyer.to_string().as_bytes());
        println!("[connected] a fact relates the sale to the buyer: {related}; the node joins them; the path leaves the buyer");
        let trigger = trigger_of(&scene.lane.walls, &scene.writer, tx).await?;
        let named = triggers(&scene.lane.walls, &scene.writer).await?;
        let agent = named.iter().find(|each| each.id() == trigger).map(|each| each.agent());
        if !related && agent == Some(scene.world.agent) { Ok(()) } else { Err(String::from("a fact relates the units, or the act names another agent")) }
    })
}

#[test]
fn correct_a_purchase_moves_the_price_from_the_buyer_and_sums_to_zero_and_state_retract_and_leave_steps_act_on_the_unit_argument() -> Result<(), String> {
    run(async {
        let scene = buying().await?;
        let gold = scene.world.measure;
        let buyer = started(&scene).await?;
        let done = applied(scene.writer.apply(buys(&scene, PRICE, buyer)?).await, "a purchase")?;
        let shop = unit_of(&scene, done.transaction(), SHOP_UNIT).await?;
        let (held_buyer, held_shop, total) = (scene.balance(buyer, gold).await?, scene.balance(shop, gold).await?, scene.held_in(gold).await?);
        println!("[correct] the buyer holds {held_buyer}, the shop {held_shop}, the wall {total}");
        if held_buyer != -PRICE || held_shop != PRICE || total != 0 {
            return Err(String::from("the purchase does not move the price from the buyer and sum to zero"));
        }
        let note = FactValue::text("renamed").map_err(shown)?;
        ok(scene.writer.apply(handing(&scene, "rename", Primitive::State, &[("note", note.clone())], &[("buyer", buyer)])?).await, "a State step on the buyer")?;
        let stated = facts(&scene).await?.iter().filter(|row| row.unit() == buyer && row.attribute() == scene.names.note && row.value().encode() == note.encode()).count();
        println!("[correct] the State step stated the note on the buyer: {stated} row(s)");
        if stated != 1 {
            return Err(String::from("the State step did not state the note on the buyer"));
        }
        ok(scene.writer.apply(handing(&scene, "unrename", Primitive::Retract, &[("note", note.clone())], &[("buyer", buyer)])?).await, "a Retract step on the buyer")?;
        let after = facts(&scene).await?.iter().filter(|row| row.unit() == buyer && row.attribute() == scene.names.note).count();
        println!("[correct] the Retract step took the note back: {after} fact rows of the note on the buyer, the assert and the retract");
        if after != 2 {
            return Err(String::from("the Retract step did not take the note back"));
        }
        denied(scene.writer.apply(handing(&scene, "leave", Primitive::Leave, &note_arguments()?, &[("buyer", buyer)])?).await, Cause::of_node(NodeRefusal::NotMember), "a Leave step of a node the same call began")?;
        println!("[correct] the Leave step expands and is judged by the engine: the buyer is no member of a node that begins in the same act, refused with its own code {}", Cause::of_node(NodeRefusal::NotMember).code());
        let visited = applied(scene.writer.apply(handing(&scene, "visit", Primitive::Join, &note_arguments()?, &[("buyer", buyer)])?).await, "a join of the buyer to a node, with no path")?;
        let joined = memberships(&scene).await?.iter().filter(|row| row.transaction() == visited.transaction() && row.member() == Member::Record(buyer)).count();
        println!("[correct] a call that only joins the buyer wrote {joined} membership row of the buyer");
        if joined == 1 && scene.held_in(gold).await? == 0 { Ok(()) } else { Err(String::from("the join of the buyer is missing, or the gold does not sum to zero")) }
    })
}

#[test]
fn enforced_a_missing_unknown_other_wall_wrong_kind_and_not_yours_unit_argument_is_each_refused_with_its_code_and_a_declaration_that_misuses_a_unit_parameter_is_no_kind() -> Result<(), String> {
    run(async {
        let scene = buying().await?;
        let second = buying().await?;
        let gold = scene.world.measure;
        let buyer = started(&scene).await?;
        let abroad = started(&second).await?;
        let paid = applied(scene.writer.apply(buys(&scene, PRICE, buyer)?).await, "a purchase")?;
        let shop = unit_of(&scene, paid.transaction(), SHOP_UNIT).await?;
        let others = second_agent(&scene).await?;
        let theirs = others_customer(&scene, &others).await?;
        let given = Scene::arguments(PRICE)?;
        let before = common::image(&scene.lane.walls, &scene.writer).await?;
        let mut with_text = given.clone();
        with_text.push(("buyer", FactValue::text("a name").map_err(shown)?));
        let refusals: Vec<(&str, Result<Outcome, engine::refusal::Refusal>, Cause)> = vec![
            ("no unit argument", scene.writer.apply(scene.calls("buy", 1, Primitive::Move, &given)?).await, argument(KindRefusal::ArgumentMissing)),
            ("a unit argument no parameter declares", scene.writer.apply(handing(&scene, "buy", Primitive::Move, &given, &[("buyer", buyer), ("seller", buyer)])?).await, argument(KindRefusal::ArgumentUnknown)),
            ("the unit given twice", scene.writer.apply(handing(&scene, "buy", Primitive::Move, &given, &[("buyer", buyer), ("buyer", buyer)])?).await, argument(KindRefusal::ArgumentUnknown)),
            ("a fact given for the unit parameter", scene.writer.apply(handing(&scene, "buy", Primitive::Move, &with_text, &[("buyer", buyer)])?).await, argument(KindRefusal::ArgumentUnknown)),
            ("a unit no wall holds", scene.writer.apply(buys(&scene, PRICE, id::issue())?).await, unknown()),
            ("the nil unit", scene.writer.apply(buys(&scene, PRICE, Uuid::nil())?).await, unknown()),
            ("a unit of another wall", scene.writer.apply(buys(&scene, PRICE, abroad)?).await, unknown()),
            ("a unit of another kind", scene.writer.apply(buys(&scene, PRICE, shop)?).await, wrong_kind()),
            ("a unit of another agent", scene.writer.apply(buys(&scene, PRICE, theirs)?).await, not_yours()),
            ("a unit of another agent that the call only joins", scene.writer.apply(handing(&scene, "visit", Primitive::Join, &note_arguments()?, &[("buyer", theirs)])?).await, not_yours()),
        ];
        let mut failed = Vec::new();
        for (what, got, want) in refusals {
            match &got {
                Ok(Outcome::Refused(done)) if done.cause() == want => println!("[enforced] {what}: refused with {}", want.code()),
                Ok(Outcome::Repeated(done)) if done.cause() == want => println!("[enforced] {what}: refused with {} (a repeat)", want.code()),
                other => failed.push(format!("{what}: want {want:?} {}, got {other:?}", want.code())),
            }
        }
        let after = common::image(&scene.lane.walls, &scene.writer).await?;
        if before.units != after.units || before.holdings != after.holdings || before.facts != after.facts {
            failed.push(String::from("a refused call wrote a row"));
        }
        let customer_unit = || ParameterType::Unit(CUSTOMER.to_owned());
        let cases: Vec<(&str, Result<Operation, KindRefusal>, KindRefusal)> = vec![
            ("a unit parameter no step reads", Operation::declared(&[("buyer", customer_unit())], Primitive::Start, vec![Bound::start("sale", SALE_UNIT, &[]).map_err(shown)?], &[]), KindRefusal::ParameterUnused),
            ("a State step on a unit the call made", Operation::declared(&[("note", ParameterType::Fact(FactType::Text))], Primitive::State, vec![Bound::start("sale", SALE_UNIT, &[]).map_err(shown)?, Bound::state("sale", &[(scene.names.note, "note")]).map_err(shown)?], &[]), KindRefusal::UnitUnknown),
            ("a Retract step on a name no parameter holds", Operation::declared(&[("note", ParameterType::Fact(FactType::Text))], Primitive::Retract, vec![Bound::retract("ghost", &[(scene.names.note, "note")]).map_err(shown)?], &[]), KindRefusal::UnitUnknown),
            ("a unit made under a unit parameter's name", Operation::declared(&[("buyer", customer_unit())], Primitive::Start, vec![Bound::start("buyer", SALE_UNIT, &[]).map_err(shown)?], &[]), KindRefusal::UnitRepeated),
            ("a unit parameter named as a fact parameter", Operation::declared(&[("buyer", ParameterType::Fact(FactType::Text)), ("buyer", customer_unit())], Primitive::Start, vec![Bound::start("sale", SALE_UNIT, &[(scene.names.note, "buyer")]).map_err(shown)?], &[]), KindRefusal::ParameterRepeated),
            ("a Leave of a node no step names", Operation::declared(&[("buyer", customer_unit())], Primitive::Leave, vec![Bound::leave("buyer", "nowhere").map_err(shown)?], &[]), KindRefusal::UnitUnknown),
            ("a path from a name that is no unit parameter and no made unit", Operation::declared(&[("price", ParameterType::Fact(FactType::Amount))], Primitive::Move, vec![Bound::start("shop", SHOP_UNIT, &[]).map_err(shown)?, Bound::path(gold, "price", "buyer", "shop").map_err(shown)?], &[]), KindRefusal::UnitUnknown),
        ];
        for (what, got, want) in cases {
            match got {
                Err(cause) if cause == want => println!("[enforced] {what}: no kind, {}", cause.code()),
                other => failed.push(format!("{what}: want {want:?}, got {other:?}")),
            }
        }
        if failed.is_empty() { Ok(()) } else { Err(failed.join("; ")) }
    })
}

#[test]
fn atomic_a_purchase_whose_path_from_the_unit_argument_is_refused_after_its_starts_and_its_node_were_judged_writes_none_of_them() -> Result<(), String> {
    run(async {
        let scene = buying().await?;
        let good = applied(scene.writer.apply(buys(&scene, PRICE, started(&scene).await?)?).await, "a purchase")?;
        let (held, command) = customer(&scene, HELD_CUSTOMER, false)?;
        ok(scene.writer.apply(command).await, "a held customer is started")?;
        let before = (common::image(&scene.lane.walls, &scene.writer).await?, memberships(&scene).await?.len(), scene.held_starts().await?.len());
        let outcome = scene.writer.apply(handing(&scene, "buy held", Primitive::Move, &Scene::arguments(PRICE)?, &[("buyer", held.unit())])?).await.map_err(shown)?;
        let caused = match &outcome {
            Outcome::Refused(done) => done.cause(),
            Outcome::Repeated(done) => done.cause(),
            Outcome::Applied(_) | Outcome::Unproven(_) => return Err(format!("a purchase by a buyer that may not owe was not refused: {outcome:?}")),
        };
        let after = (common::image(&scene.lane.walls, &scene.writer).await?, memberships(&scene).await?.len(), scene.held_starts().await?.len());
        println!("[atomic] the purchase by a buyer that may not owe is refused with {} ({caused:?}); unit rows {} before and {} after, membership rows {} and {}", caused.code(), before.2, after.2, before.1, after.1);
        let whole = started_in(&scene, good.transaction()).await?.len() == 2 && memberships(&scene).await?.iter().filter(|row| row.transaction() == good.transaction()).count() == 2 && paths(&scene).await?.iter().filter(|row| row.transaction() == good.transaction()).count() == 1;
        if before.2 == after.2 && before.1 == after.1 && before.0.units == after.0.units && before.0.facts == after.0.facts && before.0.holdings == after.0.holdings && before.0.paths == after.0.paths && whole {
            Ok(())
        } else {
            Err(String::from("a refused call left a row of its steps, or a good call did not write all of its steps"))
        }
    })
}

#[test]
fn isolated_a_call_cannot_reach_a_unit_of_another_wall_and_each_wall_writes_into_its_own_rows() -> Result<(), String> {
    run(async {
        let first = buying().await?;
        let second = buying().await?;
        let (here, there) = (started(&first).await?, started(&second).await?);
        let before = common::image(&second.lane.walls, &second.writer).await?;
        denied(first.writer.apply(buys(&first, PRICE, there)?).await, unknown(), "a unit of the second wall named in a call of the first")?;
        let on_first = applied(first.writer.apply(buys(&first, PRICE, here)?).await, "the first wall's own buyer")?;
        let on_second = applied(second.writer.apply(buys(&second, PRICE, there)?).await, "the second wall's own buyer")?;
        denied(second.writer.apply(buys(&second, PRICE, here)?).await, unknown(), "a unit of the first wall named in a call of the second")?;
        let (held_here, held_there) = (first.balance(here, first.world.measure).await?, second.balance(there, second.world.measure).await?);
        let started_first: BTreeSet<Uuid> = started_in(&first, on_first.transaction()).await?.into_iter().map(|(unit, _kind)| unit).collect();
        let started_second: BTreeSet<Uuid> = started_in(&second, on_second.transaction()).await?.into_iter().map(|(unit, _kind)| unit).collect();
        let reached = first.held_starts().await?.iter().any(|row| row.unit() == there) || second.held_starts().await?.iter().any(|row| row.unit() == here);
        println!("[isolated] the first wall's buyer holds {held_here}, the second's {held_there}; a wall holds the other's unit: {reached}; units shared {}", started_first.intersection(&started_second).count());
        let after = common::image(&second.lane.walls, &second.writer).await?;
        let kept = before.units.iter().all(|row| after.units.contains(row)) && before.holdings.iter().all(|row| after.holdings.contains(row));
        if held_here == -PRICE && held_there == -PRICE && !reached && started_first.intersection(&started_second).count() == 0 && kept { Ok(()) } else { Err(String::from("a call reached the other wall's unit, or a wall wrote the other's rows")) }
    })
}

#[test]
fn concurrent_eight_callers_make_eighty_purchases_by_one_buyer_each_applied_once_and_the_buyer_owes_exactly_what_was_paid() -> Result<(), String> {
    run(async {
        let scene = Arc::new(buying().await?);
        let buyer = started(&scene).await?;
        let barrier = Arc::new(tokio::sync::Barrier::new(8));
        let mut callers = Vec::new();
        let mut owed = 0_i64;
        for caller in 0..8_i64 {
            for each in 0..10_i64 {
                owed = owed.checked_add(PRICE.saturating_add(caller.saturating_mul(10).saturating_add(each))).ok_or_else(|| String::from("a sum overflowed"))?;
            }
            let (scene, barrier) = (Arc::clone(&scene), Arc::clone(&barrier));
            callers.push(tokio::spawn(async move {
                let _wait = barrier.wait().await;
                let mut done = Vec::new();
                for each in 0..10_i64 {
                    let call = buys(&scene, PRICE.saturating_add(caller.saturating_mul(10).saturating_add(each)), buyer)?;
                    done.push(applied(scene.writer.apply(call).await, "a purchase")?.transaction());
                }
                Ok::<_, String>(done)
            }));
        }
        let mut transactions = BTreeSet::new();
        for caller in callers {
            transactions.extend(caller.await.map_err(shown)??);
        }
        let started = scene.held_starts().await?;
        let units: BTreeSet<Uuid> = started.iter().map(|row| row.unit()).collect();
        let held = scene.balance(buyer, scene.world.measure).await?;
        let sums = scene.held_in(scene.world.measure).await?;
        println!("[concurrent] {} purchases applied by one buyer, who holds {held} (owes {owed}), {} distinct unit ids, the wall's gold sums to {sums}", transactions.len(), units.len());
        if transactions.len() == 80 && held == -owed && units.len() == started.len() && sums == 0 { Ok(()) } else { Err(String::from("a purchase was lost or doubled, the buyer's holding is not what was paid, or the gold does not sum to zero")) }
    })
}

#[test]
fn audited_a_refused_call_with_a_unit_argument_names_its_agent_its_code_and_its_reason_and_the_stored_call_names_the_unit_it_was_judged_with() -> Result<(), String> {
    run(async {
        let scene = buying().await?;
        let buyer = started(&scene).await?;
        let shop = unit_of(&scene, applied(scene.writer.apply(buys(&scene, PRICE, buyer)?).await, "a purchase")?.transaction(), SHOP_UNIT).await?;
        let done = refused(scene.writer.apply(buys(&scene, PRICE, shop)?).await, wrong_kind(), "a unit of another kind")?;
        let good = applied(scene.writer.apply(buys(&scene, PRICE, buyer)?).await, "a second purchase")?;
        let headers: Vec<transaction::Header<Cause, Read>> = rows(&scene.lane.walls, &scene.writer, store::transaction::Column::Table).await?;
        let header = headers.iter().find(|each| each.id() == done.transaction()).ok_or("the refusal has no transaction row")?;
        let recorded = match header.outcome() {
            transaction::outcome::Outcome::Refused(cause) => Some(cause),
            transaction::outcome::Outcome::Applied => None,
        };
        println!("[audited] the refusal is a transaction row with reason {:?} and cause {:?}", header.reason(), recorded.clone().map(|cause| cause.code()));
        for tx in [done.transaction(), good.transaction()] {
            let trigger = trigger_of(&scene.lane.walls, &scene.writer, tx).await?;
            let held = triggers(&scene.lane.walls, &scene.writer).await?;
            let named = held.iter().find(|each| each.id() == trigger).ok_or("the act names no trigger")?;
            if named.agent() != scene.world.agent {
                return Err(String::from("an act names another agent than the one that proved it"));
            }
        }
        let refused_call = stored(&scene, done.transaction()).await?;
        let applied_call = stored(&scene, good.transaction()).await?;
        let names = refused_call.contains(&shop.to_string()) && applied_call.contains(&buyer.to_string()) && applied_call.contains("\"buy\"");
        println!("[audited] the stored refused call names the unit it was judged with, and the stored applied call names its buyer: {names}");
        if recorded == Some(wrong_kind()) && names { Ok(()) } else { Err(String::from("the recorded cause is not JG1274, or a stored call does not name its unit")) }
    })
}

#[test]
fn compile_proof_a_fact_holds_no_unit_id_a_unit_parameter_is_matched_with_its_case_and_a_unit_argument_is_an_id() -> Result<(), String> {
    crate::programs::all_of(&[
        "a-fact-type-has-no-unit-case.rs",
        "a-fact-holds-no-unit-id.rs",
        "a-unit-parameter-needs-its-case.rs",
        "a-unit-argument-is-an-id-not-a-fact.rs",
        "a-unit-parameter-compiles.rs",
        "a-parts-of-an-expansion-are-read-not-made-compiles.rs",
        "an-expansion-literal-is-private.rs",
    ])
}

#[test]
fn load_two_thousand_purchases_by_eight_callers_each_with_a_buyer_handed_in_and_checked_against_its_start_row() -> Result<(), String> {
    run(async {
        let scene = Arc::new(buying().await?);
        const ACTS: usize = 2_000;
        let mut buyers = Vec::new();
        for _caller in 0..8_usize {
            buyers.push(started(&scene).await?);
        }
        let before = scene.held_starts().await?.len();
        let began = Instant::now();
        let mut callers = Vec::new();
        for (caller, buyer) in buyers.iter().copied().enumerate() {
            let scene = Arc::clone(&scene);
            callers.push(tokio::spawn(async move {
                let mut times = Vec::new();
                let mut each = caller;
                while each < ACTS {
                    let call = buys(&scene, PRICE, buyer)?;
                    let at = Instant::now();
                    ok(scene.writer.apply(call).await, "a purchase")?;
                    times.push(at.elapsed().as_micros());
                    each = each.saturating_add(8);
                }
                Ok::<_, String>(times)
            }));
        }
        let mut times = Vec::new();
        for caller in callers {
            times.extend(caller.await.map_err(shown)??);
        }
        let ms = began.elapsed().as_millis();
        let (p99, rate) = (p99(&mut times)?, per_second(ACTS, ms)?);
        println!("[load] {ACTS} purchases, each with its buyer handed in and checked, by 8 callers: {ms} ms, {rate} acts a second, p99 {} ms (the cell's floor: 500 a second, p99 50 ms)", p99 / 1000);
        println!("[load] local figures only; the load bar's size (10 companies, 200,000 units, two rounds, the restart) is the box job");
        let gold = scene.held_in(scene.world.measure).await?;
        let mut owed = 0_i64;
        for buyer in &buyers {
            owed = owed.checked_add(scene.balance(*buyer, scene.world.measure).await?).ok_or_else(|| String::from("a sum overflowed"))?;
        }
        let expected = i64::try_from(ACTS).map_err(shown)?.checked_mul(PRICE).ok_or_else(|| String::from("a sum overflowed"))?;
        let made = scene.held_starts().await?.len().saturating_sub(before);
        if gold == 0 && owed == -expected && made == ACTS.saturating_mul(2) { Ok(()) } else { Err(format!("the purchases did not all land whole: gold {gold}, buyers hold {owed}, want {}, units made {made}", -expected)) }
    })
}
