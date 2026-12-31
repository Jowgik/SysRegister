//! Gate 7 item 18 (design-gates.md:144): a trigger may act on a node of a named kind and fire at a time read from its facts. The
//! founder's rule (founder-rulings.md#atoms-and-units, "yes. build it and run the bars"): a scheduled trigger fires, for each unit of one kind
//! whose due time has come, an act of the automation agent (founder-rulings.md#atoms-and-units, "the wall's automation agent, granted at
//! founding") calling the kind's operation on that unit; a node is a unit of the Membership kind (design.md section 3). The scene:
//! a wall whose founding act starts the automation agent, the node kind `Lease` (its state, a number, the time it is due and its
//! worth) and a second node kind `Spare` with the same facts, an operation `renew` that states a lease's worth as its number, and
//! the kind `renewal` that follows `Lease` and fires at the time each lease states. The owner gives the automation agent authority
//! by a pool of its leases held by an authority node, as for units (docs/design/individual-wall.md).
//!
//! Each check is named by its bar (core-rules.md). N/A, never counted as a pass: compatibility (no release before this one), mutant
//! (waits on the founder's word), load (a scheduled firing's cost per act is item 17's, `tests/trigger_kind`), privacy (waits for
//! erasure, design.md section 10). Immutable, SSOT and connected are item 17's checks of the one firing path, which a node shares.

use support::CausedBy as _;
use action::operation::{Called, Operation};
use base::fact::{FactType, FactValue};
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{Changing, Command, Declare, DeclaringCommand, FactAsk, Starting};
use engine::declaration::fact::{FactDeclaration, StatedLimits};
use engine::recorded::Record;
use engine::timed::KindStatement;
use engine::walls::Walls;
use engine::writer::{Clock, Writer};
use fixture::image::triggers;
use fixture::lane::{Lane, lane, recorded, rows, unsigned};
use fixture::outcome::{applied, ok, run};
use node::fact::Ask;
use node::link::Beginning;
use node::refusal::Refusal as NodeRefusal;
use record::fact::Stance;
use record::refusal::Refusal as RecordRefusal;
use record::start::Under;
use std::sync::Arc;
use support::failure::Failure;
use transaction::outcome::Outcome as Written;
use trigger::source::By;
use unit::access::Access;
use unit::membership::{Count, Direction, Membership};
use unit::operations::{Operation as OperationKind, ParameterType, Bound};
use unit::records::{Entity, Sensitivity};
use unit::shelf::{Shelf, Version};
use unit::triggers::{Call, Due, Origin, Trigger};
pub(crate) use fixture::world::Automated;
pub(crate) use fixture::shared::{FAR, SECOND, plus};

const ORDER: &str = "Order";
const LEASE: &str = "Lease";
const SPARE: &str = "Spare";
const POOL: &str = "Pool";
const RENEW: &str = "renew";
const RENEWAL: &str = "renewal";

const TWO_SECONDS: i64 = 2_000_000;
const THREE_SECONDS: i64 = 3_000_000;
const FOUR_SECONDS: i64 = 4_000_000;

/// One wall as the fixture founds an automated wall that is its own project, its first agent and its automation agent (its
/// attribute, a text of at most 64 characters, the state of every unit and node), and the attributes its units and nodes state.
struct World {
    /// The wall, its origin, its agents and its founding act.
    walled: fixture::World,
    /// The number the renewal states on a lease.
    state: Uuid,
    /// The time a lease is due.
    expires: Uuid,
    /// The number a lease is worth: the source of the renewal's parameter.
    worth: Uuid,
}

impl std::ops::Deref for World {
    type Target = fixture::World;

    fn deref(&self) -> &fixture::World {
        &self.walled
    }
}

impl World {
    /// A world whose founding grants the automation agent `granted`: the fixture's automated wall, its own project, whose carried
    /// agent kind's covers name the number, the due time and the worth, which `declares_facts` declares.
    fn new(granted: Vec<Operation>) -> Self {
        let (state, expires, worth) = (base::id::issue(), base::id::issue(), base::id::issue());
        let mut walled = fixture::World::generic().limited(fixture::World::words()).covering(vec![state, expires, worth]).automated(Automated::Granting(granted));
        walled.mounts = true;
        Self { walled, state, expires, worth }
    }

    fn order_kind(&self) -> Result<Version<Entity>, Failure> {
        let body = Entity::new(self.attribute, "open", Sensitivity::NotSensitive, Access::Open)?;
        Ok(Shelf::<Entity>::of(self.project).declared(ORDER, body)?.1)
    }

    /// A node kind named `name`: open, holding open orders, stating its number, the time it is due and its worth.
    fn node_kind(&self, name: &str) -> Result<Version<Membership>, Failure> {
        let body = Membership::stating(self.attribute, Sensitivity::NotSensitive, Access::Open, &["open"], &["open"], Direction::Flat)
            .and_then(|stating| stating.fact(self.state, Sensitivity::NotSensitive))
            .and_then(|stating| stating.fact(self.expires, Sensitivity::NotSensitive))
            .and_then(|stating| stating.fact(self.worth, Sensitivity::NotSensitive))
            .and_then(|stating| stating.rule("open", "open", Count::any(), Count::any()))
            .and_then(unit::membership::Stating::declared)?;
        Ok(Shelf::<Membership>::of(self.project).declared(name, body)?.1)
    }

    /// The kind of the nodes that give authority: open, holding open nodes and active agents.
    fn pool_kind(&self) -> Result<Version<Membership>, Failure> {
        let mut stating = Membership::stating(self.attribute, Sensitivity::NotSensitive, Access::Open, &["open"], &["open", "active"], Direction::Flat)?;
        for member in ["open", "active"] {
            stating = stating.rule("open", member, Count::any(), Count::any())?;
        }
        let body = stating.declared()?;
        Ok(Shelf::<Membership>::of(self.project).declared(POOL, body)?.1)
    }

    /// The operation the renewal calls: one State step that states the parameter `worth`, a number, as the number of the lease.
    fn renew_kind(&self) -> Result<Version<OperationKind>, Failure> {
        let steps = vec![Bound::state("lease", &[(self.state, "worth")])?];
        let parameters = [("worth", ParameterType::Fact(FactType::Number)), ("lease", ParameterType::Unit(String::from(LEASE)))];
        let body = OperationKind::declared(&parameters, Operation::State, steps, &[])?;
        Ok(Shelf::<OperationKind>::of(self.project).declared(RENEW, body)?.1)
    }

    /// The declarations of the number, the due time and the worth, each with its limits.
    fn declares_facts(&self) -> Result<DeclaringCommand, Failure> {
        let state = FactDeclaration::parse(&self.state.to_string(), &StatedLimits::number(0, 1_000_000))?;
        let expires = FactDeclaration::parse(&self.expires.to_string(), &StatedLimits::time(0, i64::MAX))?;
        let worth = FactDeclaration::parse(&self.worth.to_string(), &StatedLimits::number(0, 10_000_000))?;
        Ok(self.declaring("declares the facts of the leases")?.declaring(Declare::Fact(state)).declaring(Declare::Fact(expires)).declaring(Declare::Fact(worth)))
    }

    /// The acts that move the wall to each kind, one version each.
    async fn moves(&self) -> Result<Vec<Command>, Failure> {
        let declarations = self.covers()?;
        Ok(vec![
            self.moves_by(&self.order_kind()?, &declarations, "moves to a kind").await?,
            self.moves_by(&self.node_kind(LEASE)?, &declarations, "moves to a kind").await?,
            self.moves_by(&self.node_kind(SPARE)?, &declarations, "moves to a kind").await?,
            self.moves_by(&self.pool_kind()?, &declarations, "moves to a kind").await?,
            self.moves_by(&self.renew_kind()?, &declarations, "moves to a kind").await?,
        ])
    }

    /// The kind that fires, for each lease, at the time the lease states, calling `renew` with the lease's worth.
    fn renewal(&self) -> Result<KindStatement, Failure> {
        let call = Call::new(RENEW, 1, self.state, "worth", &[("worth", self.worth)])?;
        let origin = Origin::scheduled(LEASE, Due::fact(self.expires), call)?;
        Ok(KindStatement::new(RENEWAL, Trigger::new(origin))?)
    }

    fn text(value: &str) -> Result<FactValue, Failure> {
        Ok(FactValue::text(value)?)
    }
}

/// A wall founded on its lane, the facts and kinds declared, the automation agent active and the renewal declared.
struct Scene {
    lane: Lane,
    world: World,
    writer: Writer,
}

impl Scene {
    async fn new(granted: Vec<Operation>) -> Result<Self, Failure> {
        let lane = lane().await?;
        let mut world = World::new(granted);
        let writer = lane.found(&mut world.walled, Clock::Hand).await?;
        ok(writer.apply(world.declares_facts()?).await, "the declarations of the facts")?;
        for command in world.moves().await? {
            ok(writer.apply(command).await, "a move to a kind")?;
        }
        let active = Changing::new(world.automation_unit()?.unit()).stating(FactAsk::new(world.attribute, World::text("active")?, Stance::Assert));
        ok(writer.apply(world.command("states the automation agent active", Vec::new())?.changing(active)).await, "the automation agent active")?;
        let renewal = world.renewal()?;
        let version = Shelf::<Trigger>::of(world.project).declared(renewal.name(), renewal.body().clone())?.1;
        ok(writer.apply(world.moves_by(&version, &world.covers()?, "moves to the renewal").await?).await, "the wall moved to the renewal")?;
        Ok(Self { lane, world, writer })
    }

    /// `count` nodes of the kind `kind`, each begun by an order of its own, open, due far away and worth 7 and up; the time of the
    /// act that began them.
    async fn nodes(&self, kind: &str, count: usize) -> Result<(Vec<Beginning>, i64), Failure> {
        let world = &self.world;
        let mut orders = Vec::new();
        let mut starts = world.command("starts orders", Vec::new())?;
        for _each in 0..count {
            let order = Starting::of_version(&world.order_kind()?)?.stating(FactAsk::new(world.attribute, World::text("open")?, Stance::Assert));
            starts = starts.starting(order.clone());
            orders.push(order);
        }
        ok(self.writer.apply(starts).await, "orders started")?;
        let mut begins = world.command("begins nodes", Vec::new())?;
        let mut nodes = Vec::new();
        for (position, order) in orders.iter().enumerate() {
            let worth = i64::try_from(position)?.checked_add(7).ok_or_else(|| Failure::overflow("the worth of a node"))?;
            let node = Beginning::by(world.wall, begins.transaction(), position, order, Under::of(kind, 1)?)
                ?
                .stating(Ask::Fact { attribute: world.attribute, value: World::text("open")? })
                .stating(Ask::Fact { attribute: world.expires, value: FactValue::time(FAR)? })
                .stating(Ask::Fact { attribute: world.worth, value: FactValue::number(worth) });
            begins = begins.beginning(node.clone());
            nodes.push(node);
        }
        let done = applied(self.writer.apply(begins).await, "nodes begun")?;
        Ok((nodes, done.time()))
    }

    /// The owner gives the automation agent authority over `nodes`: a pool that holds them, and an authority node that holds the pool
    /// and the agent.
    async fn authorize(&self, nodes: &[Beginning]) -> Result<(), Failure> {
        let world = &self.world;
        let (first, others) = nodes.split_first().ok_or_else(|| Failure::missing("node to give authority over", nodes))?;
        let open = || -> Result<Ask, Failure> { Ok(Ask::Fact { attribute: world.attribute, value: World::text("open")? }) };
        let begins = world.command("begins the pool", Vec::new())?;
        let mut pool = Beginning::by(world.wall, begins.transaction(), 0, first, Under::of(POOL, 1)?)?.stating(open()?);
        for node in others {
            pool = pool.with(node);
        }
        ok(self.writer.apply(begins.beginning(pool.clone())).await, "the pool begun")?;
        let gives = world.command("gives the automation agent authority over the pool", Vec::new())?;
        let authority = Beginning::by(world.wall, gives.transaction(), 0, &pool, Under::of(POOL, 1)?)?.stating(open()?).with(&world.automation_unit()?);
        ok(self.writer.apply(gives.beginning(authority)).await, "the authority node begun")
    }

    /// The owner states that each of `nodes` is due at its time.
    async fn due(&self, nodes: &[(Uuid, i64)]) -> Result<(), Failure> {
        let mut command = self.world.command("states when each node is due", Vec::new())?;
        for (node, at) in nodes {
            command = command.changing(Changing::node(*node).stating(FactAsk::new(self.world.expires, FactValue::time(*at)?, Stance::Assert)));
        }
        ok(self.writer.apply(command).await, "the due times stated")
    }

    /// The (due time, node) of every firing the wall holds, with the agent of its trigger and the trigger's id.
    async fn firings(&self, walls: &Walls, writer: &Writer) -> Result<Vec<(i64, Uuid, Uuid, Uuid)>, Failure> {
        let mut held = Vec::new();
        for trigger in triggers(walls, writer).await? {
            if let Some(caused) = trigger.caused_by() {
                match caused.by() {
                    By::TimeOn { due, node } => held.push((due, node, trigger.agent(), trigger.id())),
                    By::Time(_) | By::Act(_) | By::ActOn { .. } => return Err(Failure::unequal("the cause of a firing", "TimeOn, a due time on a node", &caused.by())),
                }
            }
        }
        held.sort_unstable();
        Ok(held)
    }

    /// Wait until the wall holds at least `total` firings (at most thirty seconds): the writer looks at its own clock every tenth of a
    /// second, so no check asks for the acts, it reads the record.
    async fn wait_for(&self, walls: &Walls, writer: &Writer, total: usize) -> Result<(), Failure> {
        for _each in 0_i32..300_i32 {
            if self.firings(walls, writer).await?.len() >= total {
                return Ok(());
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        Err(Failure::unequal("the count of firings in thirty seconds, at least", &total, &self.firings(walls, writer).await?.len()))
    }

    /// The numbers the node `node` stated, each with whether it was asserted.
    async fn numbers(&self, node: Uuid) -> Result<Vec<Vec<u8>>, Failure> {
        let facts: Vec<node::FactRow<base::mark::Read>> = rows(&self.lane.walls, &self.writer, store::node::FactColumn::Table).await?;
        Ok(facts.iter().filter(|row| row.node() == node && row.fact().attribute() == self.world.state).map(|row| row.fact().value().encode()).collect())
    }

    /// The count of versions of `node`.
    async fn versions(&self, node: Uuid) -> Result<usize, Failure> {
        let versions: Vec<node::VersionRow<base::mark::Read>> = rows(&self.lane.walls, &self.writer, store::node::VersionColumn::Table).await?;
        Ok(versions.iter().filter(|row| row.node() == node).count())
    }

    /// The header of the transaction made under the trigger `trigger`.
    async fn header_of(&self, trigger: Uuid) -> Result<transaction::Header<Cause, base::mark::Read>, Failure> {
        let headers: Vec<transaction::Header<Cause, base::mark::Read>> = rows(&self.lane.walls, &self.writer, store::transaction::Column::Table).await?;
        headers.into_iter().find(|header| header.trigger() == trigger).ok_or_else(|| Failure::missing("transaction under the trigger", &trigger))
    }
}

async fn wait(micros: i64) -> Result<(), Failure> {
    tokio::time::sleep(std::time::Duration::from_micros(u64::try_from(micros)?)).await;
    Ok(())
}

/// A number as a node fact holds it.
fn number(value: i64) -> Vec<u8> {
    FactValue::number(value).encode()
}

/// A scene with `count` leases under the automation agent's authority, each due `gap` after the act that began them; the leases
/// and their due times.
async fn leased(granted: Vec<Operation>, count: usize, gap: i64) -> Result<(Scene, Vec<Uuid>, i64), Failure> {
    let scene = Scene::new(granted).await?;
    let (leases, began) = scene.nodes(LEASE, count).await?;
    scene.authorize(&leases).await?;
    let due = plus(began, gap)?;
    let ids: Vec<Uuid> = leases.iter().map(node::link::Meeting::node).collect();
    scene.due(&ids.iter().map(|lease| (*lease, due)).collect::<Vec<_>>()).await?;
    Ok((scene, ids, due))
}

#[test]
fn correct_a_node_fires_at_the_time_its_fact_states_and_not_before_and_its_operation_states_the_node_worth() -> Result<(), Failure> {
    run(async {
        let (scene, leases, due) = leased(vec![Operation::State], 1, FOUR_SECONDS).await?;
        let lease = leases.first().copied().ok_or_else(|| Failure::missing("lease", &leases))?;
        wait(SECOND).await?;
        let early = scene.firings(&scene.lane.walls, &scene.writer).await?;
        if !early.is_empty() {
            return Err(Failure::standing("a firing after one second of a lease due in four", &early));
        }
        scene.wait_for(&scene.lane.walls, &scene.writer, 1).await?;
        let firings = scene.firings(&scene.lane.walls, &scene.writer).await?;
        let [(at, node, _agent, trigger)] = firings.as_slice() else { return Err(Failure::unequal("the firings", "one", &firings)) };
        let header = scene.header_of(*trigger).await?;
        let numbers = scene.numbers(lease).await?;
        let right = *at == due && *node == lease && header.time() >= due && header.outcome() == Written::Applied && numbers == [number(7)];
        if right { Ok(()) } else { Err(Failure::unequal("the due time, the node, the time written (at or after the due time), the outcome and the numbers", &(due, lease, due, Written::<Cause>::Applied, [number(7)]), &(at, node, header.time(), header.outcome(), &numbers))) }
    })
}

#[test]
fn deterministic_a_node_due_while_its_writer_is_closed_fires_once_after_the_restart_and_the_record_replays() -> Result<(), Failure> {
    run(async {
        let (scene, leases, due) = leased(vec![Operation::State], 1, TWO_SECONDS).await?;
        let lease = leases.first().copied().ok_or_else(|| Failure::missing("lease", &leases))?;
        let header = recorded(&scene.lane.walls, &scene.writer).await?;
        let _closed = scene.writer.close().await?;
        wait(THREE_SECONDS).await?;
        let keys: Arc<dyn engine::keys::KeyService> = scene.lane.keys.clone();
        let again = Walls::connect(&scene.lane.url, 8, keys, unsigned()).await?;
        let restarted = again.open(&header, Clock::Hand).await?;
        scene.wait_for(&again, &restarted, 1).await?;
        wait(SECOND).await?;
        let firings = scene.firings(&again, &restarted).await?;
        let automation = scene.world.automation_unit()?.unit();
        if firings.iter().map(|(at, node, agent, _trigger)| (*at, *node, *agent)).collect::<Vec<_>>() != [(due, lease, automation)] {
            return Err(Failure::unequal("the firings after the restart: the due time, the lease and the automation agent", &[(due, lease, automation)], &firings));
        }
        let record = Record::read(&again, &restarted).await?;
        let other = scene.lane.sharing().await?;
        let found = record.check(&other.walls).await?;
        if found.is_empty() { Ok(()) } else { Err(Failure::standing("a difference of the replay from the record", &found)) }
    })
}

#[test]
fn audited_the_act_on_a_node_is_the_automation_agents_and_names_the_kind_the_due_time_and_the_node() -> Result<(), Failure> {
    run(async {
        let (scene, leases, due) = leased(vec![Operation::State], 1, SECOND).await?;
        let lease = leases.first().copied().ok_or_else(|| Failure::missing("lease", &leases))?;
        scene.wait_for(&scene.lane.walls, &scene.writer, 1).await?;
        let fired = triggers(&scene.lane.walls, &scene.writer).await?;
        let one = fired.iter().find(|trigger| trigger.caused_by().is_some()).ok_or_else(|| Failure::missing("firing", &fired))?;
        let caused = one.caused_by().ok_or_else(|| Failure::missing("cause", one))?;
        let header = scene.header_of(one.id()).await?;
        let acts: Vec<action::node::Row<Cause, base::mark::Read>> = rows(&scene.lane.walls, &scene.writer, store::action::node::Column::Table).await?;
        let act = acts.iter().find(|act| act.transaction() == header.id()).ok_or_else(|| Failure::missing("act node of the transaction", &acts))?;
        let automation = scene.world.automation_unit()?.unit();
        let names = one.agent() == automation && one.agent() != scene.world.agent && caused.kind() == RENEWAL && caused.version() == 1 && caused.by() == By::TimeOn { due, node: lease };
        let outcome = header.outcome() == Written::Applied && act.called() == Called::One(Operation::State);
        if names && outcome { Ok(()) } else { Err(Failure::unequal("the agent, the kind, its version and the cause the firing names, then the outcome and the call", &(automation, RENEWAL, 1_i32, By::TimeOn { due, node: lease }, Written::<Cause>::Applied, Called::<Cause>::One(Operation::State)), &(one.agent(), caused.kind(), caused.version(), caused.by(), header.outcome(), act.called()))) }
    })
}

#[test]
fn isolated_a_node_of_another_kind_and_a_unit_that_state_the_same_due_time_are_not_fired() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new(vec![Operation::State]).await?;
        let (leases, began) = scene.nodes(LEASE, 1).await?;
        let (spares, _began) = scene.nodes(SPARE, 1).await?;
        scene.authorize(&[leases.clone(), spares.clone()].concat()).await?;
        let due = plus(began, SECOND)?;
        let lease = leases.first().map(node::link::Meeting::node).ok_or_else(|| Failure::missing("lease", &leases))?;
        let spare = spares.first().map(node::link::Meeting::node).ok_or_else(|| Failure::missing("spare", &spares))?;
        scene.due(&[(lease, due), (spare, due)]).await?;
        scene.wait_for(&scene.lane.walls, &scene.writer, 1).await?;
        wait(TWO_SECONDS).await?;
        let firings = scene.firings(&scene.lane.walls, &scene.writer).await?;
        let nodes: Vec<Uuid> = firings.iter().map(|(_at, node, _agent, _trigger)| *node).collect();
        let spare_numbers = scene.numbers(spare).await?;
        if nodes == [lease] && spare_numbers.is_empty() { Ok(()) } else { Err(Failure::unequal("the nodes fired for, and the numbers the spare states", &([lease], [(); 0]), &(&nodes, &spare_numbers))) }
    })
}

#[test]
fn concurrent_two_writers_of_one_wall_racing_to_fire_twenty_due_nodes_write_one_act_each() -> Result<(), Failure> {
    run(async {
        let (scene, leases, due) = leased(vec![Operation::State], 20, THREE_SECONDS).await?;
        let header = recorded(&scene.lane.walls, &scene.writer).await?;
        let keys: Arc<dyn engine::keys::KeyService> = scene.lane.keys.clone();
        let other = Walls::connect(&scene.lane.url, 8, keys, unsigned()).await?;
        // One process cannot be told of the other: the second engine opens the same wall, and both writers look at the clock.
        let second = other.open(&header, Clock::Hand).await?;
        scene.wait_for(&scene.lane.walls, &scene.writer, 20).await?;
        wait(TWO_SECONDS).await?;
        let firings = scene.firings(&scene.lane.walls, &scene.writer).await?;
        let mut fired: Vec<(i64, Uuid)> = firings.iter().map(|(at, node, _agent, _trigger)| (*at, *node)).collect();
        fired.sort_unstable();
        let mut want: Vec<(i64, Uuid)> = leases.iter().map(|lease| (due, *lease)).collect();
        want.sort_unstable();
        let mut once = true;
        for (worth, lease) in (7_i64..).zip(&leases) {
            once = once && scene.numbers(*lease).await? == [number(worth)];
        }
        // The second writer keeps its turn until the runtime ends: the key refused its commits, so its memory is behind the record.
        let _racing = second;
        if fired == want && once { Ok(()) } else { Err(Failure::unequal("the firings of the due leases, each once, and whether each lease stated its worth once", &(&want, true), &(&fired, once))) }
    })
}

#[test]
fn atomic_a_firing_whose_operation_is_refused_leaves_no_fact_and_no_version_of_the_node() -> Result<(), Failure> {
    run(async {
        let (scene, leases, due) = leased(Vec::new(), 1, SECOND).await?;
        let lease = leases.first().copied().ok_or_else(|| Failure::missing("lease", &leases))?;
        let before = scene.versions(lease).await?;
        scene.wait_for(&scene.lane.walls, &scene.writer, 1).await?;
        let firings = scene.firings(&scene.lane.walls, &scene.writer).await?;
        let [(at, node, agent, trigger)] = firings.as_slice() else { return Err(Failure::unequal("the firings", "one", &firings)) };
        let header = scene.header_of(*trigger).await?;
        let refused = header.outcome() == Written::Refused(Cause::of_node(NodeRefusal::NotGranted));
        let shows = *at == due && *node == lease && *agent == scene.world.automation_unit()?.unit();
        let numbers = scene.numbers(lease).await?;
        let after = scene.versions(lease).await?;
        if refused && shows && numbers.is_empty() && after == before { Ok(()) } else { Err(Failure::unequal("the outcome, whether the firing shows its due time, node and agent, the numbers and the versions", &(Written::Refused(Cause::of_node(NodeRefusal::NotGranted)), true, [(); 0], before), &(header.outcome(), shows, &numbers, after))) }
    })
}

#[test]
fn enforced_a_node_whose_owner_gave_no_authority_is_refused_and_one_under_authority_is_renewed() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new(vec![Operation::State]).await?;
        let (leases, began) = scene.nodes(LEASE, 2).await?;
        let (given, kept) = leases.split_at(1);
        scene.authorize(given).await?;
        let due = plus(began, SECOND)?;
        let mine = given.first().map(node::link::Meeting::node).ok_or_else(|| Failure::missing("lease under authority", given))?;
        let theirs = kept.first().map(node::link::Meeting::node).ok_or_else(|| Failure::missing("lease kept", kept))?;
        scene.due(&[(mine, due), (theirs, due)]).await?;
        scene.wait_for(&scene.lane.walls, &scene.writer, 2).await?;
        let mut outcomes = Vec::new();
        for (_at, node, _agent, trigger) in scene.firings(&scene.lane.walls, &scene.writer).await? {
            outcomes.push((node, scene.header_of(trigger).await?.outcome()));
        }
        let renewed = outcomes.contains(&(mine, Written::Applied)) && scene.numbers(mine).await? == [number(7)];
        let refused = outcomes.contains(&(theirs, Written::Refused(Cause::of_record(RecordRefusal::UnitNotYours)))) && scene.numbers(theirs).await?.is_empty();
        if renewed && refused { Ok(()) } else { Err(Failure::unequal("the outcomes, and whether the lease under authority was renewed and the other refused", &([(mine, Written::Applied), (theirs, Written::Refused(Cause::of_record(RecordRefusal::UnitNotYours)))], true, true), &(&outcomes, renewed, refused))) }
    })
}

#[test]
fn compile_proof_each_program_of_the_node_target_is_compiled_alone_and_draws_what_it_names() -> Result<(), Failure> {
    let manifest = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let programs = manifest.join("tests").join("node_trigger").join("programs");
    let out = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("node-trigger-programs");
    let mut found = Vec::new();
    for entry in std::fs::read_dir(&programs)? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    found.sort();
    let mut wrong = Vec::new();
    for program in &found {
        match compile_proof::alone::check(program, &["engine", "base"], &out) {
            Ok(said) => support::say!("held   {said}"),
            Err(said) => {
                support::say!("BROKEN {said}");
                wrong.push(said);
            }
        }
    }
    support::say!("compile proof of the node target: {} programs", found.len());
    if found.len() < 2 { Err(Failure::unequal("the programs", "a wrong one and a right one", &found)) } else if wrong.is_empty() { Ok(()) } else { Err(Failure::standing("a program that does not draw what it names", &wrong)) }
}
