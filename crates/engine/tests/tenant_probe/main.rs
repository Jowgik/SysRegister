//! The tenant probe (docs/defects.md row 128; the founder, 2026-12-17: "a developer using sysregister for his app may have users. he/she
//! needs isolation per user and per role. that's tenant, rls and rbac. we must have them."). It holds the design's single tenant to the
//! engine as it stands: one product's wall, a keeper agent standing for the token key (ADR 0005:71, not built), which starts each app
//! user as an agent of the wall, begins the user's own key (design.md E1: the user signs; the store holds the public key only) and
//! gives the user the grants of a role (ADR 0009: an agent grants only what it holds). Each check is named by the bar it holds and
//! asserts the refusal by its code. A check whose wanted outcome the engine does not give today says so in its own text, and stays
//! as written (`working_style.md` rule 22). No assert macro: each check returns `Result<(), Failure>`.

use action::operation::Operation;
use base::id::Uuid;
use engine::cause::Cause;
use engine::command::{Changing, NewGrant, Starting};
use engine::grant::Clause;
use engine::outcome::Outcome;
use engine::refusal::Refusal;
use engine::writer::Writer;
use fixture::image::triggers;
use fixture::lane::trigger_of;
use fixture::mounted::one;
use fixture::outcome::{denied, ok, run, said};
use support::failure::Failure;
use fixture::world::World;
use node::refusal::Refusal as NodeRefusal;
use record::refusal::Refusal as RecordRefusal;
use std::collections::BTreeSet;
use std::sync::Arc;
use tokio::sync::Barrier;
use tokio::task::JoinHandle;
use trigger::refusal::Refusal as TriggerRefusal;

/// The app users the concurrency check registers at once, behind one barrier (core-rules.md bar 9: 20 or more).
const AT_ONCE: usize = 20;

/// The operations of the probe's one role, "member": start a unit, state a fact.
const MEMBER: [Operation; 2] = [Operation::Start, Operation::State];

/// The operations the keeper holds: the token key's acts, starting a user, beginning the user's key, and granting a role whose every
/// operation it holds itself (ADR 0009).
const KEEPER: [Operation; 4] = [Operation::Start, Operation::State, Operation::BeginKey, Operation::Grant];

/// One app user: its agent unit, and the world it signs in, under a key of its own that names it.
#[derive(Debug, Clone)]
struct AppUser {
    unit: Starting,
    world: World,
}

impl AppUser {
    fn id(&self) -> Uuid {
        self.unit.unit()
    }
}

/// The wall of one product with its keeper: the first agent starts the keeper, gives it the keeper's grants and begins its key.
async fn keeper(world: &World, writer: &Writer) -> Result<World, Failure> {
    let unit = world.starting()?;
    ok(writer.apply(world.starts(&unit)?).await, "the keeper started")?;
    for operation in KEEPER {
        let grant = NewGrant::new(operation, &unit);
        ok(writer.apply(world.command("gives the keeper one of its grants", Vec::new())?.creating_grant(&grant)?).await, "a keeper grant")?;
    }
    world.as_agent(writer, unit.unit()).await
}

/// An app user signed in through the keeper: started by the keeper, its key begun by the keeper, holding no grant yet.
async fn signed_in(world: &World, keeper: &World, writer: &Writer) -> Result<AppUser, Failure> {
    let unit = world.starting()?;
    ok(writer.apply(keeper.starts(&unit)?).await, "the keeper starts the app user's agent")?;
    let signing = keeper.as_agent(writer, unit.unit()).await?;
    Ok(AppUser { unit, world: signing })
}

/// The keeper gives `user` the member role: one grant per operation of the role.
async fn member(keeper: &World, writer: &Writer, user: &AppUser) -> Result<(), Failure> {
    for operation in MEMBER {
        let grant = NewGrant::new(operation, &user.unit);
        ok(writer.apply(keeper.command("gives the app user the member role", Vec::new())?.creating_grant(&grant)?).await, "a member grant")?;
    }
    Ok(())
}

/// A unit `user` starts and owns.
async fn owned(world: &World, writer: &Writer, user: &AppUser) -> Result<Uuid, Failure> {
    let unit = world.valued_starting(World::sides(true, true))?;
    ok(writer.apply(user.world.starts(&unit)?).await, "the app user starts a unit of its own")?;
    Ok(unit.unit())
}

/// One sign-in of the concurrency check: the agent it started and what came of the act.
#[derive(Debug)]
struct SignIn {
    agent: Uuid,
    got: Result<Outcome, Refusal>,
}

fn unproven_by(got: &Result<Outcome, Refusal>, want: &TriggerRefusal) -> bool {
    matches!(got, Ok(Outcome::Unproven(refusal)) if refusal == want)
}

#[test]
fn enforced_an_app_user_signs_only_as_itself() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let keeper = keeper(&world, &writer).await?;
        let alice = signed_in(&world, &keeper, &writer).await?;
        let bob = signed_in(&world, &keeper, &writer).await?;
        member(&keeper, &writer, &alice).await?;
        member(&keeper, &writer, &bob).await?;

        // The good case: Alice's own key, naming Alice.
        let own = writer.apply(alice.world.starts(&world.valued_starting(World::sides(true, true))?)?).await;
        support::say!("enforced: Alice starts a unit under her own key: {}", said(&own));
        ok(own, "Alice acts under her own key")?;

        // Alice's key, naming Bob: refused before any row, JG418.
        let mut forged = alice.world.clone();
        forged.agent = bob.id();
        let got = writer.apply(forged.starts(&world.valued_starting(World::sides(true, true))?)?).await;
        support::say!("enforced: Alice's key names Bob: {}", said(&got));
        if unproven_by(&got, &TriggerRefusal::AgentOfAnotherKey) {
            Ok(())
        } else {
            Err(Failure::unrefused(&TriggerRefusal::AgentOfAnotherKey, &got).within("Alice's key naming Bob"))
        }
    })
}

#[test]
fn isolated_an_app_user_changes_no_unit_of_another() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let keeper = keeper(&world, &writer).await?;
        let alice = signed_in(&world, &keeper, &writer).await?;
        let bob = signed_in(&world, &keeper, &writer).await?;
        member(&keeper, &writer, &alice).await?;
        member(&keeper, &writer, &bob).await?;
        let hers = owned(&world, &writer, &alice).await?;

        let own = writer.apply(alice.world.command("states a fact of her own unit", Vec::new())?.changing(Changing::new(hers).stating(world.fact("hers")?))).await;
        support::say!("isolated: Alice states a fact of her own unit: {}", said(&own));
        ok(own, "Alice changes her own unit")?;

        let other = writer.apply(bob.world.command("states a fact of Alice's unit", Vec::new())?.changing(Changing::new(hers).stating(world.fact("not his")?))).await;
        support::say!("isolated: Bob, holding State, states a fact of Alice's unit: {}", said(&other));
        denied(other, &Cause::of_record(RecordRefusal::UnitNotYours), "Bob changes Alice's unit")
    })
}

#[test]
fn correct_a_role_holder_acts_and_a_user_with_no_role_is_refused() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let keeper = keeper(&world, &writer).await?;
        let alice = signed_in(&world, &keeper, &writer).await?;
        let carol = signed_in(&world, &keeper, &writer).await?;
        member(&keeper, &writer, &alice).await?;

        let holder = writer.apply(alice.world.starts(&world.valued_starting(World::sides(true, true))?)?).await;
        support::say!("correct: Alice, a member, starts a unit: {}", said(&holder));
        ok(holder, "a member starts a unit")?;

        let none = writer.apply(carol.world.starts(&world.valued_starting(World::sides(true, true))?)?).await;
        support::say!("correct: Carol, holding no role, starts a unit: {}", said(&none));
        denied(none, &Cause::of_node(NodeRefusal::NotGranted), "a user with no role starts a unit")
    })
}

#[test]
fn enforced_the_keeper_grants_no_operation_it_does_not_hold() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let keeper = keeper(&world, &writer).await?;
        let alice = signed_in(&world, &keeper, &writer).await?;
        let wider = NewGrant::new(Operation::Move, &alice.unit);
        let got = writer.apply(keeper.command("gives the app user Move, which the keeper does not hold", Vec::new())?.creating_grant(&wider)?).await;
        support::say!("enforced: the keeper grants Move, not held: {}", said(&got));
        denied(got, &Cause::of_node(NodeRefusal::GrantCreatedNotHeld), "the keeper grants beyond its own grants")
    })
}

#[test]
fn atomic_a_refused_start_leaves_no_unit() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let keeper = keeper(&world, &writer).await?;
        let alice = signed_in(&world, &keeper, &writer).await?;
        let carol = signed_in(&world, &keeper, &writer).await?;
        member(&keeper, &writer, &alice).await?;

        let never = world.valued_starting(World::sides(true, true))?;
        let refused = writer.apply(carol.world.starts(&never)?).await;
        support::say!("atomic: Carol, holding no role, starts a unit: {}", said(&refused));
        denied(refused, &Cause::of_node(NodeRefusal::NotGranted), "the refused start")?;

        // The refused start left no unit: a change of it is refused with the start's own refusal.
        let after = writer.apply(alice.world.command("states a fact of a unit never started", Vec::new())?.changing(Changing::new(never.unit()).stating(world.fact("none")?))).await;
        support::say!("atomic: a change of the unit the refused act named: {}", said(&after));
        denied(after, &Cause::of_record(RecordRefusal::UnitUnknown), "a change of a unit a refused act named")
    })
}

#[test]
fn audited_an_app_users_act_names_the_app_user() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let keeper = keeper(&world, &writer).await?;
        let alice = signed_in(&world, &keeper, &writer).await?;
        member(&keeper, &writer, &alice).await?;
        let got = writer.apply(alice.world.starts(&world.valued_starting(World::sides(true, true))?)?).await;
        let done = match got {
            Ok(Outcome::Applied(done)) => done,
            other => return Err(Failure::unequal("Alice's start", &"Applied", &other)),
        };
        let trigger = trigger_of(&lane.walls, &writer, done.transaction()).await?;
        let all = triggers(&lane.walls, &writer).await?;
        let agent = all.iter().find(|held| held.id() == trigger).map(trigger::Trigger::agent).ok_or_else(|| Failure::missing("the trigger of the act", &trigger))?;
        support::say!("audited: Alice's start is read through its trigger as done by {agent}; Alice is {}", alice.id());
        if agent == alice.id() { Ok(()) } else { Err(Failure::unequal("the agent Alice's start names, Alice", &alice.id(), &agent)) }
    })
}

#[test]
fn concurrent_app_users_signed_in_at_once_each_get_one_agent() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let keeper = keeper(&world, &writer).await?;
        let gate = Arc::new(Barrier::new(AT_ONCE));
        let mut handles: Vec<JoinHandle<Result<SignIn, Failure>>> = Vec::with_capacity(AT_ONCE);
        for _each in 0..AT_ONCE {
            let unit = world.valued_starting(World::sides(true, true))?;
            let (keeper, writer, gate) = (keeper.clone(), writer.clone(), Arc::clone(&gate));
            handles.push(tokio::spawn(async move {
                let command = keeper.starts(&unit)?;
                let _leader = gate.wait().await;
                Ok(SignIn { agent: unit.unit(), got: writer.apply(command).await })
            }));
        }
        let mut agents: BTreeSet<Uuid> = BTreeSet::new();
        for handle in handles {
            let SignIn { agent, got } = handle.await??;
            ok(got, "one of the app users signed in at once")?;
            let _new = agents.insert(agent);
        }
        support::say!("concurrent: {AT_ONCE} app users signed in at once, {} agents started", agents.len());
        if agents.len() == AT_ONCE { Ok(()) } else { Err(Failure::unequal("the agents started, one a sign-in", &AT_ONCE, &agents.len())) }
    })
}

/// The design wants an app user's key begun only for an agent the wall holds (bar 4). No code refuses a key of an agent never
/// started today: `trigger::key` and `Command::beginning_key` read no start of the key's agent, so this check names the gap.
#[test]
fn connected_a_key_for_an_agent_never_started_is_refused() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let keeper = keeper(&world, &writer).await?;
        let nobody = world.valued_starting(World::sides(true, true))?;
        let mut ghost = keeper.clone();
        ghost.agent = nobody.unit();
        ghost.key = base::id::issue();
        let got = writer.apply(keeper.command("begins a key for an agent never started", Vec::new())?.beginning_key(ghost.origin_key()?.public())).await;
        support::say!("connected: the keeper begins a key for an agent never started: {}", said(&got));
        match got {
            Ok(Outcome::Refused(_) | Outcome::Repeated(_)) => Ok(()),
            other => Err(Failure::unequal("a key for an agent never started", &"a refusal", &other)),
        }
    })
}

/// The design's privacy for app users (design.md:153): an app user reads the units it owns and no other. The engine today makes a
/// grant after founding with an open scope only (`Command::creating_grant`, command.rs:1871, `Clauses::open()`), and a read grant
/// created with no record unit's facts is never within its creator's (`Created::within`, grant.rs), so this check names the gap.
#[test]
fn private_an_app_user_reads_its_own_units_and_no_other() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let keeper = keeper(&world, &writer).await?;
        let alice = signed_in(&world, &keeper, &writer).await?;
        let bob = signed_in(&world, &keeper, &writer).await?;
        member(&keeper, &writer, &alice).await?;
        member(&keeper, &writer, &bob).await?;
        let hers = owned(&world, &writer, &alice).await?;
        let his = owned(&world, &writer, &bob).await?;

        let reading = NewGrant::new(Operation::Read, &alice.unit);
        let reading = reading.within(Clause::Fields(BTreeSet::from([world.attribute])));
        let granted = writer.apply(world.command("gives Alice a read grant", Vec::new())?.creating_grant(&reading)?).await;
        support::say!("private: the first agent gives Alice a read grant after founding: {}", said(&granted));
        ok(granted, "a read grant for an app user after founding")?;

        let scope = writer.read_scope(alice.id(), vec![hers, his]).await?;
        support::say!("private: Alice's read reaches her unit: {}, Bob's unit: {}", scope.reaches(hers), scope.reaches(his));
        match (scope.reaches(hers), scope.reaches(his)) {
            (true, false) => Ok(()),
            (true, true) => Err(Failure::unequal("whether Alice's read reaches Bob's unit", &false, &true)),
            (false, true | false) => Err(Failure::unequal("whether Alice's read reaches her own unit", &true, &false)),
        }
    })
}
