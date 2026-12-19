//! The four generic kinds through the real writer (founder, 2026-11-17: "bulid the kinds first."; "remember, kinds are generic
//! properties of the units, blocks and modules. they accumulate properties from below too."; "one record makes more sense"):
//! the entity kind (facts, a state, and measures with sides when it declares them), the node membership kind, the action
//! operation kind and the transaction kind. Each bar
//! runs once per kind, named by its bar and its kind; a kind version lives only as the sealed act that carries it (the wall
//! declares it as its own project, `Carried`), so every check below is of the writer's rows and of the six action facts of the act. The rules of each kind are in `rules`. Bar 15 (privacy) and bar 13 (mutants) are not
//! run here: a kind holds no personal data and mutants wait for his word (the hand-back names both as N/A).

mod rules;

/// The kind the old call `Membership::designed(members, nodes, per_node, per_member, direction)` stated: every node holds exactly
/// `per_node` members and every member is in exactly `per_member` nodes, in the one state of each side.
pub(crate) fn designed(state: Uuid, note: Uuid, per_node: usize, per_member: usize, direction: Direction) -> Result<Membership, unit::refusal::Refusal> {
    Membership::stating(state, unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["member"], direction)?.fact(note, unit::records::Sensitivity::NotSensitive)?.rule("open", "member", Count::between(per_node, per_node)?, Count::between(per_member, per_member)?)?.declared()
}

use unit::records::Stateful;
use crate::agent_grants::{Agent, is_not_granted};
use crate::common::{Lane, World, denied, image, lane, ok, recorded, rows, run, shown, triggers};
use fixture::ProjectWall;
use fixture::sealed::Sealed;
use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use base::mark::Read;
use engine::cause::Cause;
use engine::command::{Command, Declare, DeclaringCommand};
use engine::declaration::refusal::Refusal as DeclarationRefusal;
use engine::kind_rules::carried::{Act, Carried};
use engine::kind_rules::row::Declaration;
use record::value::{Permit, Sides};
use engine::declaration::fact::FactDeclaration;
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use base::id as attribute;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use store::transaction::Column as HeaderColumn;
use tokio::sync::Barrier;
use transaction::Header;
use unit::membership::{Count, Direction, Membership};
use unit::operations::{self, Bound};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Body, Shelf, Version};
use unit::transactions::{Effect, Transaction};
use engine::kind_rules::kinds::HeldKind;

/// Which kind a check runs for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Which {
    Entity,
    Membership,
    Operation,
    Transaction,
}

/// A kind version as an act declared it and as it is read back: its name, version, class and body text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Seen {
    name: String,
    version: i64,
    class: i64,
    body: Vec<u8>,
}

fn seen<B: Body>(version: &Version<B>) -> Seen {
    Seen { name: version.name().to_owned(), version: version.version(), class: version.class().number(), body: version.encoded() }
}

/// Two versions of one kind of one class, ready to be declared by two acts.
#[derive(Debug, Clone)]
pub(crate) struct Sample {
    name: String,
    first: Carried,
    second: Carried,
    seen: Vec<Seen>,
}

fn entity(world: &World, note: Uuid, mark: Sensitivity) -> Result<Entity, String> {
    Entity::new(world.attribute, "open", Sensitivity::NotSensitive, unit::access::Access::Open).map_err(shown)?.with(note, mark).map_err(shown)?.then("open", "closed").map_err(shown)
}

/// The proof that declarations stand for the attributes the kinds of these tests name: the world's and the note, which `declaring` declares.
pub(crate) fn declarations_with_note(world: &World, note: Uuid) -> Result<Vec<FactDeclaration>, String> {
    let mut standing = world.covers()?;
    standing.push(FactDeclaration::parse(&note.to_string(), &World::any_text()).map_err(shown)?);
    Ok(standing)
}

fn both<B: Body>(defines: &ProjectWall, name: &str, first: B, second: B, declarations: &[FactDeclaration]) -> Result<(Carried, Carried, Vec<Seen>), String> {
    let (shelf, one) = Shelf::<B>::of(defines.wall()).declared(name, first).map_err(shown)?;
    let (_shelf, two) = shelf.declared(name, second).map_err(shown)?;
    let carried = |version: &Version<B>| defines.defines(version, declarations).map_err(shown);
    Ok((carried(&one)?, carried(&two)?, vec![seen(&one), seen(&two)]))
}

impl Sample {
    /// The two versions of the kind `name` of the class `which`, as the project `defines` of `world` declares them.
    pub(crate) fn of(which: Which, world: &World, defines: &ProjectWall, note: Uuid, name: &str) -> Result<Self, String> {
        let sides = Sides::declare(Permit::Allowed, Permit::Refused);
        let declarations = declarations_with_note(world, note)?;
        let one = entity(world, note, Sensitivity::NotSensitive)?;
        // The second version flips the mark of the note and adds a step: a mark changed is a version, later acts only.
        let two = entity(world, note, Sensitivity::Sensitive)?.then("closed", "open").map_err(shown)?;
        // The attributes an operation's or a transaction's actions may state: the note the kind names, as the entity kind does.
        let named: &[(Uuid, Sensitivity)] = &[(note, Sensitivity::NotSensitive)];
        let (first, second, seen) = match which {
            Which::Entity => both(defines, name, one, two.valued(sides).measuring(world.measure).map_err(shown)?, &declarations)?,
            Which::Membership => {
                let fano = designed(world.state_attribute(), note, 3, 3, Direction::Nested).map_err(shown)?;
                both(defines, name, fano, designed(world.state_attribute(), note, 3, 3, Direction::Flat).map_err(shown)?, &declarations)?
            }
            Which::Operation => {
                let parameters = [
                    ("note", operations::ParameterType::Fact(FactType::Text)),
                    ("amount", operations::ParameterType::Fact(FactType::Number)),
                    ("target", operations::ParameterType::Unit(String::from("account"))),
                ];
                let steps = || -> Result<Vec<Bound>, String> {
                    Ok(vec![Bound::start("unit", "account", &[(note, "note")]).map_err(shown)?, Bound::state("target", &[(world.attribute, "amount")]).map_err(shown)?])
                };
                let mut longer = steps()?;
                longer.push(Bound::join("node", "unit", &[], &[(note, "note")]).map_err(shown)?);
                both(
                    defines,
                    name,
                    operations::Operation::declared(&parameters, Operation::Start, steps()?, named).map_err(shown)?,
                    operations::Operation::declared(&parameters, Operation::Start, longer, named).map_err(shown)?,
                    &declarations,
                )?
            }
            Which::Transaction => both(
                defines,
                name,
                Transaction::allowing(&[Effect::Value, Effect::Fact], named).map_err(shown)?,
                Transaction::allowing(&[Effect::Value, Effect::Fact, Effect::Membership], named).map_err(shown)?,
                &declarations,
            )?,
        };
        Ok(Self { name: name.to_owned(), first, second, seen })
    }

    /// The version in force of the kind as the wall's carried declarations rebuild it, and how many kinds of its class are in force.
    fn restored(&self, declared: &[Declaration<Read>]) -> Result<(Option<Seen>, usize), String> {
        let class = self.last()?.class;
        let mut latest: BTreeMap<&str, &Declaration<Read>> = BTreeMap::new();
        for row in declared.iter().filter(|row| row.held().class().number() == class) {
            let held = latest.entry(row.name()).or_insert(row);
            if row.version() > held.version() {
                *held = row;
            }
        }
        let wanted = latest.get(self.name.as_str()).map(|row| Seen { name: row.name().to_owned(), version: row.version(), class: row.held().class().number(), body: row.held().encoded() });
        Ok((wanted, latest.len()))
    }

    fn last(&self) -> Result<&Seen, String> {
        self.seen.last().ok_or_else(|| String::from("a sample has two versions"))
    }
}

/// A wall of one world: founded, its first declarations, the attributes of the kinds declared, and a note attribute.
pub(crate) struct Kit {
    pub(crate) world: World,
    pub(crate) lane: Lane,
    pub(crate) writer: Writer,
    /// The wall as the project that declares the kinds (design.md 4.7: a kind is defined in a project).
    pub(crate) defines: ProjectWall,
    /// The sealed acts by which the project declared the kinds the data wall moves to.
    pub(crate) sealed: Sealed,
    /// Builds the starts and the steps of an entity kind; it declares nothing.
    pub(crate) note: Uuid,
}

/// A wall under the kit's project that holds the data: its units start on it, and it moves to the kinds the project declared.
pub(crate) struct Data {
    pub(crate) world: World,
    pub(crate) writer: Writer,
}

impl Data {
    /// The wall moves to `version`, which the project declared, carrying the project's sealed act, with `covers` standing for the
    /// attributes it names.
    pub(crate) async fn moves<B: Body>(&self, kit: &Kit, version: &Version<B>, covers: &[FactDeclaration], reason: &str) -> Result<(), String> {
        ok(self.writer.apply(self.world.carrying_sealed(version, kit.sealed.of(version)?, covers, reason)?).await, reason)
    }
}

fn declaring(world: &World, note: Uuid) -> Result<DeclaringCommand, String> {
    let command = world.declaring("declares the attribute the kinds name")?;
    let text = FactDeclaration::parse(&note.to_string(), &World::any_text()).map_err(shown)?;
    Ok(command.declaring(Declare::Fact(text)))
}

/// The attribute the kinds name, declared on `writer`, after the world's own.
async fn prepared(world: &World, writer: &Writer) -> Result<Uuid, String> {
    let note = attribute::issue();
    ok(writer.apply(declaring(world, note)?).await, "the first act after the world's declares the attribute the kinds name")?;
    Ok(note)
}

pub(crate) async fn kit() -> Result<Kit, String> {
    let lane = lane().await?;
    let (world, writer, defines) = lane.found_project(World::mounting(), Clock::System).await?;
    ok(writer.apply(world.bootstrap()?).await, "the first command after the founding declares the world's attribute and measure")?;
    let note = prepared(&world, &writer).await?;
    Ok(Kit { world, lane, writer, defines, sealed: Sealed::new(), note })
}

impl Kit {
    /// The project declares `version`, with `covers` standing for the attributes it names: its act is applied on the project's wall
    /// and sealed, for the walls that move to it.
    pub(crate) async fn defined<B: Body>(&self, version: &Version<B>, covers: &[FactDeclaration], reason: &str) -> Result<(), String> {
        let command = declares(&self.world, &self.defines.defines(version, covers).map_err(shown)?, reason)?;
        self.sealed.declared(&self.lane.walls, &self.writer, command, version, reason).await
    }

    /// A wall under the project that holds the data: it declares the world's attribute and measure and the note, moves to the node
    /// kind and the kinds of a unit that holds value, each declared by the project first, and starts its treasury.
    pub(crate) async fn data(&self) -> Result<Data, String> {
        let mut world = World::mounting().with_nodes();
        world.attribute = self.world.attribute;
        world.measure = self.world.measure;
        let writer = self.lane.found_under(&self.defines, &mut world, Clock::System).await?;
        ok(writer.apply(world.bootstrap()?).await, "the first command after the founding declares the world's attribute and measure")?;
        ok(writer.apply(declaring(&world, self.note)?).await, "the first act after the world's declares the attribute the kinds name")?;
        let data = Data { world, writer };
        let covers = data.world.covers()?;
        let node = data.world.open_node_kind()?;
        self.defined(&node, &covers, "the project declares the node kind").await?;
        data.moves(self, &node, &covers, "the wall moves to the node kind").await?;
        for sides in [World::sides(true, true), World::sides(false, true), World::sides(true, false)] {
            let chain = data.world.valued_chain(sides)?;
            for version in &chain {
                self.defined(version, &covers, "the project declares a kind of a unit that holds value").await?;
            }
            let last = chain.last().ok_or_else(|| String::from("the chain of versions is never empty"))?;
            data.moves(self, last, &covers, "the wall moves to the kind of a unit that holds value").await?;
        }
        ok(data.writer.apply(data.world.opens_treasury()?).await, "the second command starts the treasury")?;
        Ok(data)
    }
}

/// The act that carries `carried`: the wall declares the version as its own project.
fn stating(mut command: Command, carried: &Carried) -> Result<Command, String> {
    for fact in carried.facts().map_err(shown)? {
        command = command.action_stating(fact);
    }
    Ok(command)
}

pub(crate) fn declares(world: &World, carried: &Carried, reason: &str) -> Result<Command, String> {
    let mut command = world.command(reason, Vec::new())?;
    for fact in carried.facts().map_err(shown)? {
        command = command.action_stating(fact);
    }
    Ok(command)
}

/// The kind versions the sealed acts of the wall carry, read back from the action facts rows.
pub(crate) async fn declarations(lane: &Lane, writer: &Writer) -> Result<Vec<Declaration<Read>>, String> {
    let facts: Vec<action::fact::Row<'static, Read>> = rows(&lane.walls, writer, store::action::fact::Column::Table).await?;
    let acts: Vec<action::Row<Read>> = rows(&lane.walls, writer, store::action::Column::Table).await?;
    let mut by_action: BTreeMap<Uuid, BTreeMap<Uuid, FactValue>> = BTreeMap::new();
    for fact in facts.iter().filter(|fact| Carried::owns(fact.fact().attribute())) {
        let _before = by_action.entry(fact.action()).or_default().insert(fact.fact().attribute(), fact.fact().value().clone());
    }
    let mut found = Vec::new();
    for (action, held) in &by_action {
        let tx = acts.iter().find(|row| row.id() == *action).map(|row| row.transaction()).ok_or_else(|| String::from("the carrying act has no action row"))?;
        let restored = Carried::stored(writer.wall(), tx, held.iter().map(|(attribute, value)| (*attribute, value))).map_err(shown)?;
        if restored.act() == Act::Declared {
            found.push(restored.into_row());
        }
    }
    Ok(found)
}

impl Kit {
    pub(crate) fn sample(&self, which: Which, name: &str) -> Result<Sample, String> {
        Sample::of(which, &self.world, &self.defines, self.note, name)
    }

    async fn restored(&self, sample: &Sample) -> Result<(Option<Seen>, usize), String> {
        sample.restored(&declarations(&self.lane, &self.writer).await?)
    }
}

const KINDS: [Which; 4] = [Which::Entity, Which::Membership, Which::Operation, Which::Transaction];

async fn immutable_check(which: Which) -> Result<(), String> {
    let kit = kit().await?;
    let sample = kit.sample(which.clone(),"kind alpha")?;
    ok(kit.writer.apply(declares(&kit.world, &sample.first, "declares version 1")?).await, "version 1 declared")?;
    let before = image(&kit.lane.walls, &kit.writer).await?;
    let declared_before = declarations(&kit.lane, &kit.writer).await?;
    ok(kit.writer.apply(declares(&kit.world, &sample.second, "declares version 2")?).await, "version 2 declared")?;
    let after = image(&kit.lane.walls, &kit.writer).await?;
    let held = |earlier: &[String], later: &[String]| earlier.iter().all(|row| later.contains(row)) && later.len() > earlier.len();
    let (kept_before, kept_after) = (declared_before, declarations(&kit.lane, &kit.writer).await?);
    if held(&before.headers, &after.headers) && kept_before.iter().all(|row| kept_after.contains(row)) && kept_after.len() > kept_before.len() {
        Ok(())
    } else {
        Err(String::from("a new version of a kind changed or removed a row of the version before it"))
    }
}

async fn deterministic_check(which: Which) -> Result<(), String> {
    let lane = lane().await?;
    let (world, writer, defines) = lane.found_project(World::mounting(), Clock::System).await?;
    let note = attribute::issue();
    let sample = Sample::of(which, &world, &defines, note, "kind alpha")?;
    let commands: Vec<Command> = vec![
        world.bootstrap()?.into(),
        declaring(&world, note)?.into(),
        declares(&world, &sample.first, "declares version 1")?,
        declares(&world, &sample.second, "declares version 2")?,
        declares(&world, &sample.first, "declares version 1 again")?,
    ];
    let mut first_outcomes = Vec::new();
    for command in &commands {
        first_outcomes.push(writer.apply(command.clone()).await.map_err(shown)?);
    }
    let first = image(&lane.walls, &writer).await?;
    let by = recorded(&lane.walls, &writer).await?;
    let mut all = vec![world.founded()?];
    all.extend(first_outcomes.clone());
    let second_lane = lane.sharing().await?;
    let again = second_lane.refound(&world, &by, Clock::Replay(all)).await?;
    let mut second_outcomes = Vec::new();
    for command in &commands {
        second_outcomes.push(again.apply(command.clone()).await.map_err(shown)?);
    }
    let second = image(&second_lane.walls, &again).await?;
    let refused = first_outcomes.iter().filter(|outcome| matches!(outcome, Outcome::Refused(_))).count();
    if first_outcomes != second_outcomes || first != second {
        return Err(String::from("the replay on a second database gave other outcomes or other rows"));
    }
    if refused == 1 { Ok(()) } else { Err(format!("{refused} refusals, not the one repeat of version 1 (a version is declared once)")) }
}

async fn ssot_check(which: Which) -> Result<(), String> {
    let kit = kit().await?;
    let sample = kit.sample(which.clone(),"kind alpha")?;
    let declared_before = declarations(&kit.lane, &kit.writer).await?.len();
    ok(kit.writer.apply(declares(&kit.world, &sample.first, "declares version 1")?).await, "version 1")?;
    ok(kit.writer.apply(declares(&kit.world, &sample.second, "declares version 2")?).await, "version 2")?;
    let (restored, kinds) = kit.restored(&sample).await?;
    if restored.as_ref() != Some(sample.last()?) || kinds != 1 {
        return Err(format!("the kind in force {restored:?} is not what its acts declare, {:?}", sample.last()?));
    }
    if Some(declarations(&kit.lane, &kit.writer).await?.len()) != declared_before.checked_add(2) {
        return Err(String::from("two versions are two carried acts: the history keeps every version, the shelf only the one in force"));
    }
    Ok(())
}

async fn connected_check(which: Which) -> Result<(), String> {
    let lane = lane().await?;
    let (world, writer, defines) = lane.found_project(World::mounting(), Clock::System).await?;
    ok(writer.apply(world.bootstrap()?).await, "the first command after the founding declares the world's attribute and measure")?;
    let note = attribute::issue();
    let sample = Sample::of(which, &world, &defines, note, "kind alpha")?;
    denied(
        writer.apply(declares(&world, &sample.first, "declares a kind of attributes the wall never declared")?).await,
        Cause::Declaration(DeclarationRefusal::AttributeNotDeclared),
        "a kind declared with attributes no declaration stands for",
    )
}

async fn enforced_check(which: Which) -> Result<(), String> {
    let kit = kit().await?;
    let sample = kit.sample(which.clone(),"kind alpha")?;
    let forged = stating(Command::new(kit.world.received_with(kit.world.forged_key()?)?, String::from("a forged declaration"), Vec::new()).map_err(shown)?, &sample.first)?;
    match kit.writer.apply(forged).await {
        Ok(Outcome::Unproven(trigger::refusal::Refusal::ProofDoesNotMatch)) => {}
        other => return Err(format!("a forged declaration: want Unproven(ProofDoesNotMatch), got {other:?}")),
    }
    let data = kit.data().await?;
    let reader = Agent::new(&data.world, "the reader")?;
    ok(data.writer.apply(data.world.starts(&reader.unit)?).await, "an agent started")?;
    ok(data.writer.apply(data.world.command("an agent's key", Vec::new())?.beginning_key(reader.key_naming(&data.world, reader.id())?.public())).await, "its key begun")?;
    let got = data.writer.apply(stating(reader.command(&data.world, "declares a kind without the grant", Vec::new())?, &sample.first)?).await;
    if !is_not_granted(&got) {
        return Err(format!("an agent that holds no grant declared a kind: {got:?}"));
    }
    if kit.restored(&sample).await?.0.is_none() { Ok(()) } else { Err(String::from("a refused declaration left a kind in force")) }
}

async fn atomic_check(which: Which) -> Result<(), String> {
    let kit = kit().await?;
    let sample = kit.sample(which.clone(),"kind alpha")?;
    let before = image(&kit.lane.walls, &kit.writer).await?;
    let mut torn = kit.world.command("declares a kind whose body is no text", Vec::new())?;
    let [_act, _project, _name, _version, _class, body] = support::project::carried_attributes()?;
    for fact in sample.first.facts().map_err(shown)? {
        torn = torn.action_stating(fact);
    }
    torn = torn.action_stating(engine::command::ActFact::new(body, FactValue::number(1)));
    denied(
        kit.writer.apply(torn).await,
        Cause::Declaration(DeclarationRefusal::ValueTypeMismatch),
        "a body of the wrong type",
    )?;
    let after = image(&kit.lane.walls, &kit.writer).await?;
    if before.units == after.units && before.facts == after.facts && before.versions == after.versions && before.headers.len() == after.headers.len().saturating_sub(1) && kit.restored(&sample).await?.0.is_none() {
        Ok(())
    } else {
        Err(String::from("a refused declaration left a unit, a version, a fact or a carried version behind"))
    }
}

async fn isolated_check(which: Which) -> Result<(), String> {
    let kit = kit().await?;
    let (other, writer_b, defines_b) = kit.lane.found_project(World::mounting(), Clock::System).await?;
    ok(writer_b.apply(other.bootstrap()?).await, "the first command after the founding declares the world's attribute and measure")?;
    let note_b = prepared(&other, &writer_b).await?;
    let sample = kit.sample(which.clone(),"kind alpha")?;
    ok(kit.writer.apply(declares(&kit.world, &sample.first, "declares in the first wall")?).await, "declared in the first wall")?;
    let theirs = Sample::of(which, &other, &defines_b, note_b, "kind alpha")?;
    let seen_by_b = theirs.restored(&declarations(&kit.lane, &writer_b).await?)?;
    if seen_by_b.0.is_some() || seen_by_b.1 != 0 {
        return Err(String::from("a kind declared in one wall is in force in another"));
    }
    if kit.restored(&sample).await?.0.is_some() { Ok(()) } else { Err(String::from("the wall that declared the kind lost it")) }
}

async fn concurrent_check(which: Which) -> Result<(), String> {
    let kit = kit().await?;
    for round in 0..20 {
        let sample = kit.sample(which.clone(),&format!("kind round {round}"))?;
        let gate = Arc::new(Barrier::new(2));
        let mut handles = Vec::new();
        for _caller in 0..2 {
            let (writer, gate, command) = (kit.writer.clone(), Arc::clone(&gate), declares(&kit.world, &sample.first, "declares the same kind")?);
            handles.push(tokio::spawn(async move {
                let _leader = gate.wait().await;
                writer.apply(command).await.map_err(shown)
            }));
        }
        let mut applied = 0_usize;
        for handle in handles {
            match handle.await.map_err(shown)?? {
                Outcome::Applied(_) => applied = applied.saturating_add(1),
                Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_) => {}
            }
        }
        if applied != 1 {
            return Err(format!("round {round}: {applied} of two identical declarations were applied, not one"));
        }
    }
    let (_in_force, kinds) = kit.restored(&kit.sample(which.clone(),"kind round 0")?).await?;
    if kinds == 20 { Ok(()) } else { Err(format!("{kinds} kinds are in force after 20 rounds, not 20")) }
}

async fn audited_check(which: Which) -> Result<(), String> {
    let kit = kit().await?;
    let sample = kit.sample(which.clone(),"kind alpha")?;
    let command = declares(&kit.world, &sample.first, "declares version 1 of a kind for the audit")?;
    ok(kit.writer.apply(command.clone()).await, "declared")?;
    let headers: Vec<Header<Cause, Read>> = rows(&kit.lane.walls, &kit.writer, HeaderColumn::Table).await?;
    let header = headers.iter().find(|header| header.id() == command.transaction()).ok_or_else(|| String::from("the declaration wrote no transaction"))?;
    if header.reason() != "declares version 1 of a kind for the audit" {
        return Err(format!("the declaration's reason {:?} is not the one stated", header.reason()));
    }
    let held = triggers(&kit.lane.walls, &kit.writer).await?;
    let trigger = held.iter().find(|trigger| trigger.id() == header.trigger()).ok_or_else(|| String::from("the declaration names no trigger the wall holds"))?;
    if trigger.agent() == kit.world.agent { Ok(()) } else { Err(String::from("the declaration shows another agent than the one the origin proved")) }
}

async fn compatible_check(which: Which) -> Result<(), String> {
    let kit = kit().await?;
    let sample = kit.sample(which.clone(),"kind alpha")?;
    ok(kit.writer.apply(declares(&kit.world, &sample.first, "declares version 1")?).await, "version 1")?;
    let first_facts: Vec<String> = declarations(&kit.lane, &kit.writer).await?.iter().map(|row| format!("{row:?}")).collect();
    let first_seen = kit.restored(&sample).await?.0;
    ok(kit.writer.apply(declares(&kit.world, &sample.second, "declares version 2")?).await, "version 2")?;
    let later: Vec<String> = declarations(&kit.lane, &kit.writer).await?.iter().map(|row| format!("{row:?}")).collect();
    let now = kit.restored(&sample).await?.0;
    let versions = (first_seen.as_ref().map(|each| each.version), now.as_ref().map(|each| each.version));
    if first_facts.iter().all(|row| later.contains(row)) && versions == (Some(1), Some(2)) && now.as_ref() == Some(sample.last()?) {
        Ok(())
    } else {
        Err(format!("a new version changed what was declared before it, or is not the one in force: {versions:?}"))
    }
}

async fn load_check(which: Which) -> Result<(), String> {
    const ACTS: usize = 200;
    let kit = kit().await?;
    let mut commands = Vec::new();
    for each in 0..ACTS {
        commands.push(declares(&kit.world, &kit.sample(which.clone(),&format!("kind load {each}"))?.first, "declares a kind under load")?);
    }
    let started = std::time::Instant::now();
    for command in commands {
        ok(kit.writer.apply(command).await, "a kind declared under load")?;
    }
    let micros = started.elapsed().as_micros();
    let per_act = micros.checked_div(u128::try_from(ACTS).map_err(shown)?).ok_or_else(|| String::from("no act"))?;
    println!("load {which:?}: {ACTS} declarations, {micros} us in all, {per_act} us per act (build with --release for the figure that counts)");
    Ok(())
}

/// One test per bar and kind: `$check` run for `$which`.
macro_rules! per_kind {
    ($check:ident: $($name:ident => $which:expr),+ $(,)?) => {
        $(#[test]
        fn $name() -> Result<(), String> {
            run($check($which))
        })+
    };
}

per_kind!(immutable_check:
    immutable_entity_a_new_version_changes_no_row_of_the_one_before => Which::Entity,
    immutable_membership_a_new_version_changes_no_row_of_the_one_before => Which::Membership,
    immutable_operation_a_new_version_changes_no_row_of_the_one_before => Which::Operation,
    immutable_transaction_a_new_version_changes_no_row_of_the_one_before => Which::Transaction,
);

per_kind!(deterministic_check:
    deterministic_entity_a_replay_gives_the_same_outcomes_and_rows => Which::Entity,
    deterministic_membership_a_replay_gives_the_same_outcomes_and_rows => Which::Membership,
    deterministic_operation_a_replay_gives_the_same_outcomes_and_rows => Which::Operation,
    deterministic_transaction_a_replay_gives_the_same_outcomes_and_rows => Which::Transaction,
);

per_kind!(ssot_check:
    ssot_entity_the_kind_in_force_is_what_its_acts_rebuild => Which::Entity,
    ssot_membership_the_kind_in_force_is_what_its_acts_rebuild => Which::Membership,
    ssot_operation_the_kind_in_force_is_what_its_acts_rebuild => Which::Operation,
    ssot_transaction_the_kind_in_force_is_what_its_acts_rebuild => Which::Transaction,
);

per_kind!(connected_check:
    connected_entity_a_kind_of_undeclared_attributes_is_refused_jg056 => Which::Entity,
    connected_membership_a_kind_of_undeclared_attributes_is_refused_jg056 => Which::Membership,
    connected_operation_a_kind_of_undeclared_attributes_is_refused_jg056 => Which::Operation,
    connected_transaction_a_kind_of_undeclared_attributes_is_refused_jg056 => Which::Transaction,
);

per_kind!(enforced_check:
    enforced_entity_a_forged_or_ungranted_declaration_is_refused => Which::Entity,
    enforced_membership_a_forged_or_ungranted_declaration_is_refused => Which::Membership,
    enforced_operation_a_forged_or_ungranted_declaration_is_refused => Which::Operation,
    enforced_transaction_a_forged_or_ungranted_declaration_is_refused => Which::Transaction,
);

per_kind!(atomic_check:
    atomic_entity_a_refused_declaration_leaves_no_row_of_it => Which::Entity,
    atomic_membership_a_refused_declaration_leaves_no_row_of_it => Which::Membership,
    atomic_operation_a_refused_declaration_leaves_no_row_of_it => Which::Operation,
    atomic_transaction_a_refused_declaration_leaves_no_row_of_it => Which::Transaction,
);

per_kind!(isolated_check:
    isolated_entity_a_kind_of_one_wall_is_in_force_in_no_other => Which::Entity,
    isolated_membership_a_kind_of_one_wall_is_in_force_in_no_other => Which::Membership,
    isolated_operation_a_kind_of_one_wall_is_in_force_in_no_other => Which::Operation,
    isolated_transaction_a_kind_of_one_wall_is_in_force_in_no_other => Which::Transaction,
);

per_kind!(concurrent_check:
    concurrent_entity_two_callers_of_one_declaration_get_one_outcome_each_in_20_rounds => Which::Entity,
    concurrent_membership_two_callers_of_one_declaration_get_one_outcome_each_in_20_rounds => Which::Membership,
    concurrent_operation_two_callers_of_one_declaration_get_one_outcome_each_in_20_rounds => Which::Operation,
    concurrent_transaction_two_callers_of_one_declaration_get_one_outcome_each_in_20_rounds => Which::Transaction,
);

per_kind!(audited_check:
    audited_entity_a_declaration_shows_its_reason_trigger_and_agent => Which::Entity,
    audited_membership_a_declaration_shows_its_reason_trigger_and_agent => Which::Membership,
    audited_operation_a_declaration_shows_its_reason_trigger_and_agent => Which::Operation,
    audited_transaction_a_declaration_shows_its_reason_trigger_and_agent => Which::Transaction,
);

per_kind!(compatible_check:
    compatibility_entity_a_new_version_changes_later_acts_only => Which::Entity,
    compatibility_membership_a_new_version_changes_later_acts_only => Which::Membership,
    compatibility_operation_a_new_version_changes_later_acts_only => Which::Operation,
    compatibility_transaction_a_new_version_changes_later_acts_only => Which::Transaction,
);

per_kind!(load_check:
    load_entity_time_per_declaration => Which::Entity,
    load_membership_time_per_declaration => Which::Membership,
    load_operation_time_per_declaration => Which::Operation,
    load_transaction_time_per_declaration => Which::Transaction,
);

/// The five kinds are five classes, each its own number, and a version of one class is read back by no other class's body.
#[test]
fn correct_each_kind_has_its_own_class_and_no_other_class_reads_its_body() -> Result<(), String> {
    run(async {
        let kit = kit().await?;
        let mut classes = BTreeSet::new();
        for which in KINDS {
            let sample = kit.sample(which.clone(),"kind alpha")?;
            let _new = classes.insert(sample.last()?.class);
        }
        if classes.len() != KINDS.len() {
            return Err(String::from("two kinds share a class number"));
        }
        let entity = kit.sample(Which::Entity, "kind alpha")?;
        let body = &entity.last()?.body;
        match Shelf::<Membership>::restored_from(kit.writer.wall(), &[(entity.last()?.class, String::from("kind alpha"), 1, body.clone())]) {
            Err(unit::refusal::Refusal::ClassMismatch) => Ok(()),
            other => Err(format!("an entity read as a membership: want ClassMismatch (JG1202), got {other:?}")),
        }
    })
}
