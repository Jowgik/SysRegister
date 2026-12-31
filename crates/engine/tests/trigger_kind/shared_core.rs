//! What the trigger kind checks and the scheduled-fire load check share: a fresh database, a wall with its first agent, the
//! commands that declare a number attribute, start a unit with a state and declare a kind of trigger, and the reading of the rows
//! back through the units' own types. No assert macro (clippy.toml): each check returns `Result<(), Failure>`. The database is the one
//! `DATABASE_URL` names; each check makes a database of its own on it.

use unit::records::Stateful;
use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Starting};
use record::fact::Stance;
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::timed::KindStatement;
use engine::writer::{Clock, Writer};
use node::link::Beginning;
use unit::membership::{Count, Direction, Membership, Stating};
use unit::operations::{Operation as OperationKind, ParameterType, Bound};
use unit::records::Entity;
use unit::shelf::{Shelf, Version};
use unit::triggers::{Call, Due, Origin, Trigger};
use support::failure::Failure;
pub(crate) use fixture::outcome::{ok, run};
pub(crate) use fixture::lane::{Lane, lane};
pub(crate) use fixture::world::Automated;

/// One wall as the fixture founds an automated wall that is its own project, its first agent and its automation agent (its
/// attribute, a text of at most 64 characters, the status of every unit and node), and the attributes its units state beside it.
#[derive(Debug)]
pub(crate) struct World {
    /// The wall, its origin, its agents and its founding act.
    pub(crate) walled: fixture::World,
    /// The attribute of the number a unit states: the unit's state, moved by a trigger kind.
    pub(crate) state: Uuid,
    /// The attribute of the time an order states as when it lapses.
    pub(crate) expires: Uuid,
    /// The attribute of the number an order is worth: the fact the stamp operation's parameter is sourced from.
    pub(crate) worth: Uuid,
    /// The last version the project declared of each trigger kind, by its name: a kind declared again is the version after it.
    versions: std::sync::Mutex<std::collections::BTreeMap<String, i64>>,
}

impl std::ops::Deref for World {
    type Target = fixture::World;

    fn deref(&self) -> &fixture::World {
        &self.walled
    }
}

/// The kind of the units the reacting kinds follow, and the operation kind they call.
pub(crate) const ORDER: &str = "Order";
pub(crate) const STAMP: &str = "stamp";
/// The kind of the nodes that give authority: the owner's pool of orders and the node that holds the pool and the agents.
pub(crate) const POOL: &str = "Pool";

impl World {
    /// A world whose founding states `automated` for the automation agent: the fixture's automated wall, its own project, whose
    /// carried agent kind's covers name the state, when an order lapses and what it is worth, which `declares_state` declares.
    pub(crate) fn new(automated: Automated) -> Self {
        let (state, expires, worth) = (base::id::issue(), base::id::issue(), base::id::issue());
        let mut walled = fixture::World::generic().limited(fixture::World::words()).covering(vec![state, expires, worth]).automated(automated);
        walled.mounts = true;
        Self { walled, state, expires, worth, versions: std::sync::Mutex::new(std::collections::BTreeMap::new()) }
    }

    /// A command of the first agent that declares the attributes of the units' state beside the status, which the founding act declares.
    fn declares_state(&self) -> Result<DeclaringCommand, Failure> {
        let state = FactDeclaration::parse(&self.state.to_string(), &StatedLimits::number(0, 1_000_000))?;
        let expires = FactDeclaration::parse(&self.expires.to_string(), &StatedLimits::time(0, i64::MAX))?;
        let worth = FactDeclaration::parse(&self.worth.to_string(), &StatedLimits::number(0, 10_000_000))?;
        Ok(DeclaringCommand::new(self.received()?, String::from("declares the state of a unit"))?.declaring(Declare::Fact(state)).declaring(Declare::Fact(expires)).declaring(Declare::Fact(worth)))
    }

    /// The kind of an order: it starts open, moves to paid, and states a number (its receipt).
    pub(crate) fn order_kind(&self) -> Result<Version<Entity>, Failure> {
        let body = Entity::new(self.attribute, "open", unit::records::Sensitivity::NotSensitive, unit::access::Access::Open)
            .and_then(|entity| entity.with(self.state, unit::records::Sensitivity::NotSensitive))
            .and_then(|entity| entity.with(self.expires, unit::records::Sensitivity::NotSensitive))
            .and_then(|entity| entity.with(self.worth, unit::records::Sensitivity::NotSensitive))
            .and_then(|entity| entity.then("open", "paid"))?;
        Ok(Shelf::<Entity>::of(self.project).declared(ORDER, body)?.1)
    }

    /// The operation kind a caused kind calls: one State step that uses the parameter `worth`, a number, as the fact of `worth` on the
    /// unit parameter `unit`, an order.
    fn stamp_kind(&self) -> Result<Version<OperationKind>, Failure> {
        let steps = vec![Bound::state("unit", &[(self.state, "worth")])?];
        let parameters = [("worth", ParameterType::Fact(FactType::Number)), ("unit", ParameterType::Unit(String::from(ORDER)))];
        let body = OperationKind::declared(&parameters, Operation::State, steps, &[])?;
        Ok(Shelf::<OperationKind>::of(self.project).declared(STAMP, body)?.1)
    }

    /// The kind of a node: open, holding members that are open or paid orders, active agents or open nodes, with no rule on counts.
    fn pool_kind(&self) -> Result<Version<Membership>, Failure> {
        let mut stating = Membership::stating(self.attribute, unit::records::Sensitivity::NotSensitive, unit::access::Access::Open, &["open"], &["open", "paid", "active"], Direction::Flat)?;
        for member in ["open", "paid", "active"] {
            stating = stating.rule("open", member, Count::any(), Count::any())?;
        }
        let body = Stating::declared(stating)?;
        Ok(Shelf::<Membership>::of(self.project).declared(POOL, body)?.1)
    }

    /// The commands of the first agent that move the wall to the order kind, the stamp operation kind and the node kind, one version
    /// each.
    async fn moves_to_kinds(&self) -> Result<Vec<Command>, Failure> {
        let covers = self.covers()?;
        Ok(vec![
            self.moves_by(&self.order_kind()?, &covers, "moves to a kind").await?,
            self.moves_by(&self.stamp_kind()?, &covers, "moves to a kind").await?,
            self.moves_by(&self.pool_kind()?, &covers, "moves to a kind").await?,
        ])
    }

    /// An order to start: open, of the kind the reacting kinds follow.
    pub(crate) fn order(&self) -> Result<Starting, Failure> {
        Ok(Starting::of_version(&self.order_kind()?)?
            .stating(FactAsk::new(self.attribute, FactValue::text("open")?, Stance::Assert))
            .stating(FactAsk::new(self.worth, FactValue::number(1), Stance::Assert)))
    }

    /// The two acts of the first agent that start `orders` and then join each to the owner's pool `pool` (a start and a join are two
    /// operations, so two acts).
    pub(crate) fn starts(&self, pool: &Beginning, orders: &[Starting]) -> Result<Vec<Command>, Failure> {
        let mut start = self.command("starts orders", Vec::new())?;
        let mut join = self.command("joins orders to the pool", Vec::new())?;
        for order in orders {
            start = start.starting(order.clone());
            join = join.joining(order, pool);
        }
        Ok(vec![start, join])
    }

    /// The three acts that give the automation agent authority over the orders of the first agent (the individual wall,
    /// docs/design/individual-wall.md): the first agent starts an order, begins its pool with it, then begins the authority node that
    /// holds the pool and the automation agent. Returns the pool and the commands.
    pub(crate) fn gives_authority(&self) -> Result<(Beginning, Vec<Command>), Failure> {
        let node = || -> Result<node::fact::Ask, Failure> { Ok(node::fact::Ask::Fact { attribute: self.attribute, value: FactValue::text("open")? }) };
        let under = || record::start::Under::of(POOL, 1);
        let seed = self.order()?;
        let starts = self.command("starts an order", Vec::new())?.starting(seed.clone());
        let begins = self.command("begins the pool with it", Vec::new())?;
        let pool = Beginning::by(self.wall, begins.transaction(), 0, &seed, under()?)?.stating(node()?);
        let gives = self.command("gives the automation agent authority over the pool", Vec::new())?;
        let agent = self.automation.clone().ok_or_else(|| Failure::missing("automation agent, made when the wall is known", &self.wall))?;
        let authority = Beginning::by(self.wall, gives.transaction(), 0, &pool, under()?)?.stating(node()?).with(&agent);
        let states = self.command("states the automation agent active", Vec::new())?.changing(Changing::new(agent.unit()).stating(FactAsk::new(self.attribute, FactValue::text("active")?, Stance::Assert)));
        Ok((pool.clone(), vec![starts, begins.beginning(pool), states, gives.beginning(authority)]))
    }

    /// The command that moves the wall to `statement`, a kind of trigger, at the version after the last one the project declared of its
    /// name (`versions`): the project declares it and the wall moves to it carrying that act sealed (design.md 4.7), the one door since
    /// the old one was retired (founder, 2026-12-17: "I don't see any reason to keep old door").
    pub(crate) async fn declares(&self, statement: KindStatement) -> Result<Command, Failure> {
        let version = {
            let mut versions = self.versions.lock()?;
            let count = versions.entry(statement.name().to_owned()).or_insert(0);
            *count = count.checked_add(1).ok_or_else(|| Failure::overflow("the count of versions of a kind"))?;
            let mut versions_held = Shelf::<Trigger>::of(self.project);
            let mut made = None;
            for _each in 0..*count {
                let (next, version) = versions_held.declared(statement.name(), statement.body().clone())?;
                versions_held = next;
                made = Some(version);
            }
            made.ok_or_else(|| Failure::missing("version of this kind", statement.name()))?
        };
        self.moves_by(&version, &self.covers()?, "moves to a kind of trigger").await
    }

    /// A command of the first agent that states the time `at` as when the order `order` lapses.
    pub(crate) fn lapses(&self, order: Uuid, at: i64) -> Result<Command, Failure> {
        Ok(self.command("states when an order lapses", Vec::new())?.changing(Changing::new(order).stating(FactAsk::new(self.expires, FactValue::time(at)?, Stance::Assert))))
    }

    /// The call of `operation` at `version` that states, as the receipt of an order, the argument of `worth`, which the order's own
    /// fact of its worth supplies.
    pub(crate) fn call(&self, operation: &str, version: i64) -> Result<Call, Failure> {
        Ok(Call::new(operation, version, self.state, "worth", &[("worth", self.worth)])?)
    }

    /// A kind of trigger that fires for each order at the time the order states as when it lapses, calling the operation `operation`
    /// at `version`, which states the number `value` as the receipt of the order.
    pub(crate) fn expiring(&self, name: &str, operation: &str, version: i64) -> Result<KindStatement, Failure> {
        let call = self.call(operation, version)?;
        let origin = Origin::scheduled(ORDER, Due::fact(self.expires), call)?;
        Ok(KindStatement::new(name, Trigger::new(origin))?)
    }
}

/// A wall founded on `clock` with the automation agent `automated` states, on a lane of its own.
pub(crate) async fn founded_as(clock: Clock, automated: Automated) -> Result<(Lane, World, Writer), Failure> {
    let lane = lane().await?;
    let (world, writer) = founded_on(&lane, clock, automated).await?;
    Ok((lane, world, writer))
}

/// A wall founded on the lane `lane`, with the number attribute and the status declared and the wall moved to the order kind and the
/// stamp operation kind.
pub(crate) async fn founded_on(lane: &Lane, clock: Clock, automated: Automated) -> Result<(World, Writer), Failure> {
    let mut world = World::new(automated);
    let writer = lane.found(&mut world.walled, clock).await?;
    ok(writer.apply(world.declares_state()?).await, "the declaration of the number attribute")?;
    for command in world.moves_to_kinds().await? {
        ok(writer.apply(command).await, "the move to a kind of orders")?;
    }
    Ok((world, writer))
}

/// A wall founded as `founded_as` does, whose first agent has given the automation agent authority over its pool of orders: the
/// lane, the world, the writer and the pool.
pub(crate) async fn shop(clock: Clock, automated: Automated) -> Result<(Lane, World, Writer, Beginning), Failure> {
    let (lane, world, writer) = founded_as(clock, automated).await?;
    let pool = given_authority(&world, &writer).await?;
    Ok((lane, world, writer, pool))
}

/// The two acts that give the automation agent authority, applied; the pool they begin.
pub(crate) async fn given_authority(world: &World, writer: &Writer) -> Result<Beginning, Failure> {
    let (pool, commands) = world.gives_authority()?;
    for command in commands {
        ok(writer.apply(command).await, "the authority of the automation agent")?;
    }
    Ok(pool)
}

/// `count` orders of the first agent started and joined to its pool, before any kind that follows orders is declared.
pub(crate) async fn stocked(world: &World, writer: &Writer, pool: &Beginning, count: usize) -> Result<Vec<Starting>, Failure> {
    let mut orders = Vec::new();
    for _each in 0..count {
        orders.push(world.order()?);
    }
    for command in world.starts(pool, &orders)? {
        ok(writer.apply(command).await, "orders started and joined to the pool")?;
    }
    Ok(orders)
}
