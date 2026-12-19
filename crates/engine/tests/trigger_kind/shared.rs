//! What the checks of the trigger kind share beside the core the scheduled-fire load check reads too (`shared_core.rs`): the
//! trigger kind read back, a second owner with a key of her own, the wall's commands that state a rate or a due time, call an
//! operation, declare a kind of trigger, and what a restart of a writer reads. No assert macro (clippy.toml): each check returns
//! `Result<(), String>`.

#[path = "shared_core.rs"]
mod shared_core;
pub(crate) use shared_core::*;

use support::CausedBy as _;
use action::operation::Operation;
use base::fact::FactValue;
use base::id::{self, Uuid};
use engine::command::{Changing, Command, FactAsk, Starting};
use engine::timed::KindStatement;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use record::fact::Stance;
use std::sync::Arc;
use trigger::claim::{Named, Signer};
use trigger::key::{KeyNamed, OriginKey};
use unit::records::Sensitivity;
use node::link::Beginning;
use unit::shelf::{Shelf, Version};
use unit::triggers::{Due, Origin, Trigger};
pub(crate) use fixture::outcome::applied;
pub(crate) use fixture::image::triggers;
pub(crate) use fixture::lane::rows;

/// The trigger kind version of class number `class`, named `name` at `version`, read back from `body`, as a wall's history reads it: through
/// the shelf's door `Shelf::restored_from`, as `Version::stored` is private to the unit crate.
pub(crate) fn read_trigger(class: i64, name: &str, version: i64, body: &[u8]) -> Result<Version<unit::triggers::Trigger>, unit::refusal::Refusal> {
    let shelf = Shelf::<unit::triggers::Trigger>::restored_from(id::issue(), &[(class, name.to_owned(), version, body.to_vec())])?;
    shelf.in_force(name).cloned().ok_or(unit::refusal::Refusal::VersionGap)
}

/// A second owner of the wall, Sara: an agent unit and the id and secret of the key that names it.
#[derive(Debug, Clone)]
pub(crate) struct Sara {
    agent: Starting,
    key: Uuid,
    secret: Vec<u8>,
}

impl Sara {
    /// Sara's agent, started active, with a key of her own.
    pub(crate) fn new(world: &World) -> Result<Self, String> {
        let agent = Starting::of_version(&world.agent_kind()?).map_err(shown)?.stating(FactAsk::new(world.attribute, FactValue::text("active").map_err(shown)?, Stance::Assert));
        Ok(Self { agent, key: id::issue(), secret: id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect() })
    }

    /// Sara's agent unit.
    pub(crate) fn unit(&self) -> Uuid {
        self.agent.unit()
    }
}

impl World {
    /// An act of the first agent that states the automation agent active, so that it may be a member of an authority node.
    pub(crate) fn activates_automation(&self) -> Result<Command, String> {
        let agent = self.automation_unit()?;
        Ok(self.command("states the automation agent active", Vec::new())?.changing(Changing::new(agent.unit()).stating(FactAsk::new(self.attribute, FactValue::text("active").map_err(shown)?, Stance::Assert))))
    }

    /// The acts by which one owner (the agent whose commands `make` makes) begins a pool seeded with an order of its own and an authority
    /// node that holds the pool and no agent: the owner's units are in the pool, and nobody has authority over them yet. Returns the seed order, the
    /// pool, the authority node and the acts.
    pub(crate) fn pool_and_authority(&self, make: &dyn Fn(&str) -> Result<Command, String>) -> Result<(Starting, Beginning, Beginning, Vec<Command>), String> {
        let node = || -> Result<node::fact::Ask, String> { Ok(node::fact::Ask::Fact { attribute: self.attribute, value: FactValue::text("open").map_err(shown)? }) };
        let under = || record::start::Under::of(POOL, 1).map_err(shown);
        let seed = self.order()?;
        let starts = make("starts an order")?.starting(seed.clone());
        let begins = make("begins the pool with it")?;
        let pool = Beginning::by(self.wall, begins.transaction(), 0, &seed, under()?).map_err(shown)?.stating(node()?);
        let holds = make("begins the authority node that holds the pool")?;
        let authority = Beginning::by(self.wall, holds.transaction(), 0, &pool, under()?).map_err(shown)?.stating(node()?);
        Ok((seed, pool.clone(), authority.clone(), vec![starts, begins.beginning(pool), holds.beginning(authority)]))
    }

    /// An act of the owner (`make`) that gives `agent` authority: it joins the authority node `authority`.
    pub(crate) fn lets(&self, make: &dyn Fn(&str) -> Result<Command, String>, authority: &Beginning, agent: &Starting) -> Result<Command, String> {
        Ok(make("gives the automation agent authority")?.joining(agent, authority))
    }

    /// An act of the owner (`make`) that takes `agent` out of the authority node `authority`.
    pub(crate) fn withdraws(&self, make: &dyn Fn(&str) -> Result<Command, String>, authority: &Beginning, agent: &Starting) -> Result<Command, String> {
        Ok(make("takes the automation agent out of the authority node")?.leaving(agent, authority))
    }

    /// The signer of the agent `sara`, a second owner with a key of her own that names her.
    pub(crate) fn signer_of(&self, sara: &Sara) -> Result<Signer, String> {
        let id = id::issue();
        let key = OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => sara.key, KeyNamed::Agent => sara.unit() }, &sara.secret).map_err(shown)?;
        let named = |name: Named| match name {
            Named::Wall => self.wall,
            Named::Id => id,
            Named::Agent => sara.unit(),
            Named::Action => self.action,
        };
        Signer::new(key, named, trigger::claim::Custom::Key(format!("key-{id}"))).map_err(shown)
    }

    /// A command signed by `sara`.
    pub(crate) fn command_of(&self, sara: &Sara, reason: &str) -> Result<Command, String> {
        Command::new(self.signer_of(sara)?, String::from(reason), Vec::new()).map_err(shown)
    }

    /// The acts of the first agent that make `sara` an agent of the wall: it starts her unit active, begins her key and grants her the
    /// operations she needs (Start, State, Join, Leave), each by the grant node the founding act began. The writer must be the wall's.
    pub(crate) async fn admits(&self, lane: &Lane, writer: &Writer, sara: &Sara) -> Result<(), String> {
        let started = self.command("starts Sara's agent", Vec::new())?.starting(sara.agent.clone());
        ok(writer.apply(started).await, "Sara's agent started")?;
        let key = OriginKey::new(|named| match named { KeyNamed::Origin => self.origin, KeyNamed::Id => sara.key, KeyNamed::Agent => sara.unit() }, &sara.secret).map_err(shown)?;
        ok(writer.apply(self.command("begins Sara's key", Vec::new())?.beginning_key(key.public())).await, "Sara's key")?;
        let grants: Vec<engine::grant::Row<base::mark::Read>> = rows(&lane.walls, writer, store::grant::Column::Table).await?;
        let nodes: Vec<node::Header<base::mark::Read>> = rows(&lane.walls, writer, store::node::Column::Table).await?;
        let mut command = self.command("grants Sara the operations of an owner", Vec::new())?;
        for operation in [Operation::Start, Operation::State, Operation::Join, Operation::Leave] {
            let granted = grants.iter().find(|row| row.operation() == operation).ok_or_else(|| format!("no grant node for {operation:?}"))?;
            let held = nodes.iter().find(|node| node.id() == granted.node()).ok_or_else(|| String::from("the grant node has no node row"))?;
            command = command.joining(&sara.agent, held);
        }
        ok(writer.apply(command).await, "Sara's grants")
    }

    /// A command of Sara that states the time `at` as when the order `order` lapses.
    pub(crate) fn lapses_by(&self, sara: &Sara, order: Uuid, at: i64) -> Result<Command, String> {
        Ok(self.command_of(sara, "states when an order lapses")?.changing(Changing::new(order).stating(FactAsk::new(self.expires, FactValue::time(at).map_err(shown)?, Stance::Assert))))
    }

    /// A command of the first agent that states `rate` as the worth of the order `order`.
    pub(crate) fn rated(&self, order: Uuid, rate: i64) -> Result<Command, String> {
        Ok(self.command("states a rate", Vec::new())?.changing(Changing::new(order).stating(FactAsk::new(self.worth, FactValue::number(rate), Stance::Assert))))
    }

    /// An order to start that states no worth: a unit of the followed kind that lacks a fact a call names.
    pub(crate) fn bare_order(&self) -> Result<Starting, String> {
        Ok(Starting::of_version(&self.order_kind()?).map_err(shown)?.stating(FactAsk::new(self.attribute, FactValue::text("open").map_err(shown)?, Stance::Assert)))
    }

    /// A command of the first agent that moves the order `order` to paid.
    pub(crate) fn pays(&self, order: Uuid) -> Result<Command, String> {
        Ok(self.command("pays an order", Vec::new())?.changing(Changing::new(order).stating(FactAsk::new(self.attribute, FactValue::text("paid").map_err(shown)?, Stance::Assert))))
    }

    /// A kind of trigger that fires for each order each `period` microseconds from `first` on (the kind's own due time), calling the
    /// operation `operation` at `version`, which states the number `value` as the receipt of the order.
    pub(crate) fn daily(&self, name: &str, operation: &str, version: i64, first: i64, period: i64) -> Result<KindStatement, String> {
        let call = self.call(operation, version)?;
        let origin = Origin::scheduled(ORDER, Due::period(first, period).map_err(shown)?, call).map_err(shown)?;
        KindStatement::new(name, Trigger::new(origin)).map_err(shown)
    }

    /// A kind of trigger that reacts to the changes of orders and calls the operation `operation` at `version`, which states the
    /// number `value` as the receipt of each order that changed.
    pub(crate) fn reacting(&self, name: &str, operation: &str, version: i64) -> Result<KindStatement, String> {
        let call = self.call(operation, version)?;
        KindStatement::new(name, Trigger::new(Origin::reacting(ORDER, call).map_err(shown)?)).map_err(shown)
    }

    /// A kind of trigger of the signed origin, which states the facts of `attributes`, each not sensitive.
    pub(crate) fn signed(name: &str, attributes: &[Uuid]) -> Result<KindStatement, String> {
        let mut body = Trigger::new(Origin::Signed);
        for attribute in attributes {
            body = body.with(*attribute, Sensitivity::NotSensitive).map_err(shown)?;
        }
        KindStatement::new(name, body).map_err(shown)
    }
}

/// A wall founded on `clock` whose automation agent is granted State, the number attribute declared: its lane, its world and its
/// one writer.
pub(crate) async fn founded(clock: Clock) -> Result<(Lane, World, Writer), String> {
    founded_as(clock, Automated::Granting(vec![Operation::State])).await
}

/// What a second engine over the same database needs: its url and the head store the first engine reads.
pub(crate) struct Restart {
    url: String,
    anchor: engine::walls::Anchor,
}

impl Restart {
    /// An engine of its own over the same database and the same head store, as a process started again has.
    pub(crate) async fn walls(&self, keys: &Lane) -> Result<Walls, String> {
        let service: Arc<dyn engine::keys::KeyService> = keys.keys.clone();
        Walls::connect(&self.url, 8, service, self.anchor.clone()).await.map_err(shown)
    }
}

/// A wall founded on `clock` as `founded` does, with what a restart of its writer needs.
pub(crate) async fn founded_restartable(clock: Clock) -> Result<(Lane, World, Writer, Restart), String> {
    let anchor = fixture::lane::unsigned();
    let (walls, url, keys) = fixture::lane::fresh_with(16, engine::keys::empty(), anchor.clone()).await?;
    let lane = Lane { walls: Arc::new(walls), keys, url: url.clone() };
    let (world, writer) = founded_on(&lane, clock, Automated::Granting(vec![Operation::State])).await?;
    Ok((lane, world, writer, Restart { url, anchor }))
}

/// The triggers of the wall a kind caused, each a firing.
pub(crate) async fn fired(walls: &Walls, by: &Writer) -> Result<Vec<trigger::Trigger<base::mark::Read>>, String> {
    Ok(triggers(walls, by).await?.into_iter().filter(|trigger| trigger.caused_by().is_some()).collect())
}

/// The headers of every transaction of the wall.
pub(crate) async fn headers(walls: &Walls, by: &Writer) -> Result<Vec<transaction::Header<engine::cause::Cause, base::mark::Read>>, String> {
    rows(walls, by, store::transaction::Column::Table).await
}

/// The numbers `unit` stated as its receipt, sorted.
pub(crate) async fn receipts(walls: &Walls, by: &Writer, world: &World, unit: Uuid) -> Result<Vec<i64>, String> {
    let facts: Vec<record::fact::FactRow<base::mark::Read>> = rows(walls, by, store::record::fact::FactColumn::Table).await?;
    let mut numbers = Vec::new();
    for row in facts.iter().filter(|row| row.unit() == unit && row.attribute() == world.state) {
        let held = FactValue::encode(row.value());
        let bytes: [u8; 8] = <[u8; 8]>::try_from(held.as_slice()).map_err(shown)?;
        numbers.push(i64::from_be_bytes(bytes));
    }
    numbers.sort_unstable();
    Ok(numbers)
}

/// A wall as `shop` founds it on a database whose restart a check can make, with `count` orders started and joined to the pool before
/// any kind is declared: the lane, the world, the writer, the orders and what the restart needs.
pub(crate) async fn shared_orders(count: usize) -> Result<(Lane, World, Writer, Vec<Starting>, Restart), String> {
    let (lane, world, writer, again) = founded_restartable(Clock::Hand).await?;
    let pool = given_authority(&world, &writer).await?;
    let orders = stocked(&world, &writer, &pool, count).await?;
    Ok((lane, world, writer, orders, again))
}
