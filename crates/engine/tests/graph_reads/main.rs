//! The hops of a graph read at one head of the wall (ADR 0019; `engine::read::graph`): a walk from a unit to the nodes it stands in and
//! on to their members, each listed row held to the reader's read scope; a fact the read grant does not open is not returned beside the
//! one it does; and a sensitive fact is returned as the facts read returns it, its sealed bytes. No assert macro (clippy.toml): each test
//! returns `Result<(), Failure>` (`support::failure`).

use action::operation::Operation;
use base::fact::FactValue;
use base::id::{self, Uuid};
use base::text;
use engine::command::{Declare, FactAsk, NewGrant, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::grant::Clause;
use engine::writer::Writer;
use fixture::lane::Lane;
use fixture::mounted::one;
use fixture::outcome::{ok, run};
use fixture::shared::{node_open, node_under};
use fixture::world::World;
use node::link::Beginning;
use record::fact::Stance;
use std::collections::BTreeSet;
use support::failure::Failure;
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::{Shelf, Version};

/// A wall that holds the kind Note (a state, a plain `title` and a sensitive `secret`), two notes, and one open node they both stand in.
struct Scene {
    lane: Lane,
    world: World,
    writer: Writer,
    note: Version<Entity>,
    state: Uuid,
    title: Uuid,
    secret: Uuid,
    first: Uuid,
    second: Uuid,
    node: Uuid,
}

/// A text value.
fn words(held: &str) -> Result<FactValue, Failure> {
    Ok(FactValue::text(text::parse(held)?)?)
}

impl Scene {
    /// A note started active, its title and its secret stated.
    fn note(&self, title: &str, secret: &str) -> Result<Starting, Failure> {
        Ok(Starting::of_version(&self.note)?
            .stating(FactAsk::new(self.state, words("active")?, Stance::Assert))
            .stating(FactAsk::new(self.title, words(title)?, Stance::Assert))
            .stating(FactAsk::new(self.secret, words(secret)?, Stance::Assert)))
    }

    async fn new() -> Result<Self, Failure> {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let (state, title, secret) = (id::issue(), id::issue(), id::issue());
        let body = Entity::new(state, "active", Sensitivity::NotSensitive, Access::Open)
            .and_then(|kind| kind.with(title, Sensitivity::NotSensitive))
            .and_then(|kind| kind.with(secret, Sensitivity::Sensitive))?;
        let note = Shelf::<Entity>::of(world.project).declared("note", body)?.1;
        let mut declared = world.covers()?;
        for attribute in [state, title, secret] {
            let declaration = FactDeclaration::parse(&attribute.to_string(), &world.state_limits)?;
            ok(writer.apply(world.declaring("the wall declares a fact of the note kind")?.declaring(Declare::Fact(declaration.clone()))).await, "the wall declares a note fact")?;
            declared.push(declaration);
        }
        let moving = world.moves_by(&note, &declared, "moves to the note kind").await?;
        ok(writer.apply(moving).await, "the wall moves to the note kind")?;
        let mut scene = Self { lane, world, writer, note, state, title, secret, first: id::issue(), second: id::issue(), node: id::issue() };
        let first = scene.note("first", "first secret")?;
        let second = scene.note("second", "second secret")?;
        for note in [&first, &second] {
            ok(scene.writer.apply(scene.world.starts(note)?).await, "a note is started")?;
        }
        let begins = scene.world.command("begins the node of both notes", Vec::new())?;
        let beginning = Beginning::by(scene.world.wall, begins.transaction(), 0, &first, node_under()?)?.stating(node_open()?).with(&second);
        ok(scene.writer.apply(begins.beginning(beginning.clone())).await, "the node is begun with both notes")?;
        scene.first = first.unit();
        scene.second = second.unit();
        scene.node = beginning.id();
        Ok(scene)
    }

    /// Who reads every fact of the wall: its first agent, whose read grant is within no clause.
    const fn root(&self) -> Uuid {
        self.world.agent
    }
}

#[test]
fn connected_a_walk_from_a_unit_to_its_nodes_to_their_members_reads_at_one_head() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let mut head = scene.lane.walls.head(&scene.writer).await?;
        let read = head.unit(scene.first).await?;
        let scope = scene.writer.read_scope(scene.root(), read.listed()).await?;
        let units = read.within(&scope);
        if units.len() != 1 {
            return Err(Failure::unequal("the root unit's start rows", "one", &units));
        }
        let nodes = head.nodes_of(&scope, scene.first).await?;
        if nodes.iter().map(node::Header::id).collect::<Vec<Uuid>>() != vec![scene.node] {
            return Err(Failure::unequal("the first note's nodes", &[scene.node], &nodes));
        }
        let members = head.members_of(scene.node).await?;
        let reached = scene.writer.read_scope(scene.root(), members.listed()).await?;
        let standing: BTreeSet<Uuid> = members.within(&reached).iter().map(|change| change.member().id()).collect();
        if standing != BTreeSet::from([scene.first, scene.second]) {
            return Err(Failure::unequal("the node's members, both notes", &BTreeSet::from([scene.first, scene.second]), &standing));
        }
        let facts = head.facts_of(&reached, scene.second, &[scene.title]).await?;
        if facts.iter().map(|row| row.value().clone()).collect::<Vec<FactValue>>() != vec![words("second")?] {
            return Err(Failure::unequal("the second member's title", "second", &facts));
        }
        Ok(head.end().await?)
    })
}

#[test]
fn enforcement_a_fact_outside_the_read_grant_is_not_returned_beside_the_one_it_opens() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let alice = scene.world.starting()?;
        ok(scene.writer.apply(scene.world.starts(&alice)?).await, "Alice is started")?;
        let starts = scene.world.command("gives Alice Start", Vec::new())?.creating_grant(&NewGrant::new(Operation::Start, &alice))?;
        ok(scene.writer.apply(starts).await, "Alice is given Start")?;
        let reads = scene.world.command("gives Alice a read of the title", Vec::new())?.creating_grant(&NewGrant::new(Operation::Read, &alice).within(Clause::Fields(BTreeSet::from([scene.title]))))?;
        ok(scene.writer.apply(reads).await, "Alice is given a read of the title alone")?;
        let as_alice = scene.world.as_agent(&scene.writer, alice.unit()).await?;
        let hers = scene.note("hers", "her secret")?;
        ok(scene.writer.apply(as_alice.starts(&hers)?).await, "Alice starts her own note")?;

        let mut head = scene.lane.walls.head(&scene.writer).await?;
        // The good case: the root reads both facts of her note.
        let whole = scene.writer.read_scope(scene.root(), vec![hers.unit()]).await?;
        let both: BTreeSet<Uuid> = head.facts_of(&whole, hers.unit(), &[scene.title, scene.secret]).await?.iter().map(record::fact::FactRow::attribute).collect();
        if both != BTreeSet::from([scene.title, scene.secret]) {
            return Err(Failure::unequal("the attributes of the root's read of her note, the title and the secret", &BTreeSet::from([scene.title, scene.secret]), &both));
        }
        // Alice's grant opens the title alone: the secret is not returned.
        let hers_only = scene.writer.read_scope(alice.unit(), vec![hers.unit(), scene.first]).await?;
        let opened: BTreeSet<Uuid> = head.facts_of(&hers_only, hers.unit(), &[scene.title, scene.secret]).await?.iter().map(record::fact::FactRow::attribute).collect();
        if opened != BTreeSet::from([scene.title]) {
            return Err(Failure::unequal("the attributes of Alice's read of her note, the title alone", &BTreeSet::from([scene.title]), &opened));
        }
        // A note she neither owns nor holds authority over is not listed, and no hop goes under it.
        let first_note = head.unit(scene.first).await?;
        let listed = first_note.within(&hers_only);
        if !listed.is_empty() {
            return Err(Failure::unequal("the notes Alice's grant does not reach that her read lists", "none", &listed));
        }
        match head.nodes_of(&hers_only, scene.first).await {
            Err(engine::refusal::Refusal::Node(node::refusal::Refusal::NotGranted)) => {}
            other => return Err(Failure::unrefused(&node::refusal::Refusal::NotGranted, &other).within("a hop under a note Alice's grant does not reach")),
        }
        Ok(head.end().await?)
    })
}

#[test]
fn privacy_a_sensitive_fact_is_returned_as_the_facts_read_returns_it_sealed() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let mut head = scene.lane.walls.head(&scene.writer).await?;
        let scope = scene.writer.read_scope(scene.root(), vec![scene.first]).await?;
        let graph = head.facts_of(&scope, scene.first, &[scene.secret]).await?;
        head.end().await?;
        let read = scene.lane.walls.current_facts(&scene.writer, scene.first).await?;
        let stored: Vec<FactValue> = read.iter().filter(|row| row.attribute() == scene.secret).map(|row| row.value().clone()).collect();
        let given: Vec<FactValue> = graph.iter().map(|row| row.value().clone()).collect();
        if given.len() != 1 || given != stored {
            return Err(Failure::unequal("the secret, the one value the facts read returns", &stored, &given));
        }
        // The good case beside it: the plain title is its own words, and the secret is not.
        let title = head_title(&scene).await?;
        if title != vec![words("first")?] || given == vec![words("first secret")?] {
            return Err(Failure::unequal("the title and the secret as they are returned", "the title plain and the secret sealed", &(&title, &given)));
        }
        Ok(())
    })
}

/// The first note's title, read at a head of its own.
async fn head_title(scene: &Scene) -> Result<Vec<FactValue>, Failure> {
    let mut head = scene.lane.walls.head(&scene.writer).await?;
    let scope = scene.writer.read_scope(scene.root(), vec![scene.first]).await?;
    let rows = head.facts_of(&scope, scene.first, &[scene.title]).await?;
    head.end().await?;
    Ok(rows.iter().map(|row| row.value().clone()).collect())
}
