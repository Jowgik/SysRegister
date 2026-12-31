//! The writer keeps the count of each node's members by kind and state, and of each member's nodes, and judges the count rules and the
//! node rules by it (ADR 0020, decisions 2 and 5). A class holds at most two bookings that are requested or confirmed, a node rule over
//! a set of states, and a booking is in at most one open class, a count rule: after each join, leave and state move the next act is
//! admitted or refused exactly where a count of the members made by hand says, by the writer that kept the count, by a writer that read
//! the wall again from its rows, and by a replay on a second database. Every check runs against the Postgres `DATABASE_URL` names, each
//! in a database of its own. No assert macro (clippy.toml): each returns `Result<(), Failure>` (`support::failure`).

use base::fact::FactValue;
use engine::cause::Cause;
use engine::command::{Changing, Command, FactAsk, Starting};
use engine::kind_rules::refusal::Rule as KindRule;
use engine::outcome::Outcome;
use engine::writer::{Clock, Writer};
use fixture::carry::{Carrier as _, Project as _};
use fixture::image::image;
use fixture::lane::{Lane, connect, found, lane, recorded};
use fixture::outcome::{denied, ok, run};
use fixture::world::World;
use node::fact::Ask;
use node::link::Beginning;
use operators::refusal::Refusal as OperatorRefusal;
use operators::rule::{Filter, Operand, Operator, Rule};
use operators::value::Value;
use record::fact::Stance;
use record::start::Under;
use std::sync::{Arc, Mutex};
use support::failure::Failure;
use unit::access::Access;
use unit::membership::{Count, Direction, Membership, Stating};
use unit::records::{Entity, Sensitivity, Stateful as _};
use unit::refusal::Refusal as KindRefusal;
use unit::shelf::Version;

/// The name of the node kind.
const CLASS: &str = "class";
/// The name of the member kind.
const BOOKING: &str = "booking";
/// The bookings, requested or confirmed, a class holds at most.
const SPOTS: i64 = 2;

/// The refusal of the node rule: one booking more than the class holds.
fn full() -> Cause {
    Cause::Kind(KindRule::Unit(KindRefusal::Operator(OperatorRefusal::MustBeLessOrEqual)))
}

/// The refusal of the count rule: a booking in a second open class.
fn twice() -> Cause {
    Cause::Kind(KindRule::Unit(KindRefusal::MemberDegreeWrong))
}

/// The kind of a class: every size any but by its rule, at most `SPOTS` members requested or confirmed; a booking is in at most one.
fn class_kind(state: base::id::Uuid) -> Result<Membership, Failure> {
    let taken = Filter::all().of_kind(BOOKING)?.in_states("requested", &["confirmed"])?;
    let rule = Rule::declared(Operand::Count(taken), Operator::LessThanOrEqual, Operand::Constant(Value::fact(FactValue::number(SPOTS))))?;
    let mut stating = Membership::stating(state, Sensitivity::NotSensitive, Access::Open, &["open"], &["requested", "confirmed", "cancelled"], Direction::Flat)?;
    for member in ["requested", "confirmed", "cancelled"] {
        stating = stating.rule("open", member, Count::any(), Count::at_most(1))?;
    }
    Ok(stating.ruled(rule).and_then(Stating::declared)?)
}

/// A wall that holds both kinds, with the acts it ran.
struct Scene {
    lane: Lane,
    world: World,
    writer: Writer,
    booking: Version<Entity>,
    /// What came of the founding act.
    founded: Outcome,
    /// The commands the wall ran since its founding, each with what came of it.
    ran: Mutex<Vec<(Command, Outcome)>>,
}

impl Scene {
    async fn open() -> Result<Self, Failure> {
        let lane = lane().await?;
        let wall = Box::pin(found(&lane, World::generic(), &engine::grant::operations().collect::<Vec<_>>())).await?;
        let project = *wall.project.ok_or_else(|| Failure::missing("project whose kinds the wall moves to", &wall.world.wall))?;
        let state = wall.world.attribute;
        let booking = Entity::new(state, "requested", Sensitivity::NotSensitive, Access::Open)?.then("requested", "confirmed")?.then("requested", "cancelled")?.then("confirmed", "cancelled")?;
        let booking = wall.world.version_of(BOOKING, booking)?;
        let class = wall.world.version_of(CLASS, class_kind(state)?)?;
        let scene = Self { lane, world: wall.world, writer: wall.writer, booking, founded: wall.outcome, ran: Mutex::new(Vec::new()) };
        let moves = [scene.world.carrying(&scene.lane.walls, &project, &scene.booking).await?, scene.world.carrying(&scene.lane.walls, &project, &class).await?];
        for command in moves {
            ok(Ok(scene.runs(command).await?), "the wall moves to a kind")?;
        }
        Ok(scene)
    }

    /// What came of `command`, run on the wall and kept.
    async fn runs(&self, command: Command) -> Result<Outcome, Failure> {
        let outcome = self.writer.apply(command.clone()).await?;
        self.ran.lock()?.push((command, outcome.clone()));
        Ok(outcome)
    }

    /// `N` bookings, each started, requested.
    async fn bookings<const N: usize>(&self) -> Result<[Starting; N], Failure> {
        let mut held = Vec::with_capacity(N);
        for _each in 0..N {
            let booking = Starting::of_version(&self.booking)?.stating(FactAsk::new(self.world.attribute, FactValue::text("requested")?, Stance::Assert));
            ok(Ok(self.runs(self.world.command("requests a booking", Vec::new())?.starting(booking.clone())).await?), "a booking starts")?;
            held.push(booking);
        }
        <[Starting; N]>::try_from(held).map_err(|held| Failure::unequal("the bookings started", &N, &held.len()))
    }

    /// The act that begins an open class with `first`, and the class.
    fn begins(&self, first: &Starting) -> Result<(Command, Beginning), Failure> {
        let command = self.world.command("begins a class", Vec::new())?;
        let class = Beginning::by(self.writer.wall(), command.transaction(), 0, first, Under::of(CLASS, 1)?)?.stating(Ask::Fact { attribute: self.world.attribute, value: FactValue::text("open")? });
        Ok((command.beginning(class.clone()), class))
    }

    fn joins(&self, booking: &Starting, class: &Beginning) -> Result<Command, Failure> {
        Ok(self.world.command("books a class", Vec::new())?.joining(booking, class))
    }

    fn leaves(&self, booking: &Starting, class: &Beginning) -> Result<Command, Failure> {
        Ok(self.world.command("leaves a class", Vec::new())?.leaving(booking, class))
    }

    fn moves(&self, booking: &Starting, state: &str) -> Result<Command, Failure> {
        let change = Changing::new(booking.unit()).stating(FactAsk::new(self.world.attribute, FactValue::text(state)?, Stance::Assert));
        Ok(self.world.command("moves a booking", Vec::new())?.changing(change))
    }

    /// Joins, leaves and state moves of five bookings at one class, each admitted or refused as the class's members, counted by hand in
    /// each line, say. The class then holds the first booking confirmed, the second cancelled and the fourth requested: two spots taken.
    async fn filled(&self) -> Result<([Starting; 5], Beginning), Failure> {
        let bookings = self.bookings::<5>().await?;
        let [one, two, three, four, five] = &bookings;
        let (begin, class) = self.begins(one)?;
        ok(Ok(self.runs(begin).await?), "one requested")?;
        ok(Ok(self.runs(self.joins(two, &class)?).await?), "two requested")?;
        denied(Ok(self.runs(self.joins(three, &class)?).await?), &full(), "three requested")?;
        ok(Ok(self.runs(self.moves(one, "confirmed")?).await?), "one confirmed, one requested")?;
        denied(Ok(self.runs(self.joins(three, &class)?).await?), &full(), "one confirmed, two requested")?;
        ok(Ok(self.runs(self.moves(two, "cancelled")?).await?), "one confirmed, one cancelled")?;
        ok(Ok(self.runs(self.joins(three, &class)?).await?), "one confirmed, one cancelled, one requested")?;
        denied(Ok(self.runs(self.joins(four, &class)?).await?), &full(), "one confirmed, one cancelled, two requested")?;
        ok(Ok(self.runs(self.leaves(three, &class)?).await?), "one confirmed, one cancelled")?;
        ok(Ok(self.runs(self.joins(four, &class)?).await?), "one confirmed, one cancelled, one requested again")?;
        denied(Ok(self.runs(self.joins(five, &class)?).await?), &full(), "one confirmed, one cancelled, two requested again")?;
        denied(Ok(self.runs(self.begins(one)?.0).await?), &twice(), "the first booking in a second open class")?;
        let (other, _class) = self.begins(three)?;
        ok(Ok(self.runs(other).await?), "the booking that left is in no class, so it is in one again")?;
        Ok((bookings, class))
    }
}

#[test]
fn correct_a_class_holds_its_spots_of_requested_and_confirmed_after_joins_leaves_and_state_moves() -> Result<(), Failure> {
    run(async {
        let scene = Box::pin(Scene::open()).await?;
        let ([_one, two, _three, four, five], class) = Box::pin(scene.filled()).await?;
        ok(Ok(scene.runs(scene.leaves(&two, &class)?).await?), "a cancelled booking leaves, and no spot is freed by it")?;
        denied(Ok(scene.runs(scene.joins(&five, &class)?).await?), &full(), "two spots taken still")?;
        // One act that frees a spot and takes it is judged as it leaves the class.
        let swap = scene.leaves(&four, &class)?.joining(&five, &class);
        ok(Ok(scene.runs(swap).await?), "one leaves and one joins in one act")
    })
}

#[test]
fn deterministic_a_writer_that_reads_the_wall_again_counts_as_the_writer_that_kept_the_count() -> Result<(), Failure> {
    run(async {
        let scene = Box::pin(Scene::open()).await?;
        let ([one, _two, _three, four, five], class) = Box::pin(scene.filled()).await?;
        // A second engine on the same database reads the wall from its rows alone, as a restart does.
        let header = recorded(&scene.lane.walls, &scene.writer).await?;
        let engine = connect(&scene.lane.url, 8, Arc::clone(&scene.lane.keys)).await?;
        let again = engine.open(&header, Clock::System).await?;
        denied(again.apply(scene.joins(&five, &class)?).await, &full(), "after a restart, two spots taken")?;
        denied(again.apply(scene.begins(&one)?.0).await, &twice(), "after a restart, the first booking in a second open class")?;
        ok(again.apply(scene.moves(&four, "cancelled")?).await, "after a restart, a booking is cancelled")?;
        ok(again.apply(scene.joins(&five, &class)?).await, "after a restart, the freed spot is taken")?;
        // The same wall read again by the writer that holds it.
        let held = again.restore().await?;
        if !held.is_empty() {
            return Err(Failure::standing("unit held out of a clean wall", &held));
        }
        ok(again.apply(scene.leaves(&one, &class)?).await, "after the wall is read again, the confirmed booking leaves")
    })
}

#[test]
fn deterministic_the_acts_judged_by_the_kept_counts_replay_to_the_same_outcomes_and_rows() -> Result<(), Failure> {
    run(async {
        let scene = Box::pin(Scene::open()).await?;
        let _filled = Box::pin(scene.filled()).await?;
        let ran: Vec<(Command, Outcome)> = scene.ran.lock()?.clone();
        let outcomes: Vec<Outcome> = std::iter::once(scene.founded.clone()).chain(ran.iter().map(|(_command, outcome)| outcome.clone())).collect();
        let by = recorded(&scene.lane.walls, &scene.writer).await?;
        let second = scene.lane.sharing().await?;
        let again = second.refound(&scene.world, &by, Clock::Replay(outcomes.clone())).await?;
        let mut replayed = vec![scene.founded.clone()];
        for (command, _outcome) in ran {
            replayed.push(again.apply(command).await?);
        }
        if outcomes != replayed {
            return Err(Failure::unequal("the outcomes of the replay", &outcomes, &replayed));
        }
        let (first, replay) = (image(&scene.lane.walls, &scene.writer).await?, image(&second.walls, &again).await?);
        if first == replay { Ok(()) } else { Err(Failure::unequal("the rows of the replay", &first, &replay)) }
    })
}
