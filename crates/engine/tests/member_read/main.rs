//! The member-fact measure of defect 9a (docs/defects.md row 9a): design.md 4.3 leaves undesigned how a rule over a node's
//! members is declared and computed, and the read of every member at each act is unmeasured. This builds one node with
//! `MEMBERS` members through the engine's own command path, then prints, for one join, one leave and one state move, the time
//! of the engine's own read of every member of the node as it stands after the act (the keyed read `Walls::roster`, the state
//! the engine's judge reads) and the rows that read returned, and the time of the act itself; then the same for acts at the ceiling
//! (`transaction::ceiling::MEMBERSHIPS` memberships, and that many state moves). Every number is printed, none asserted: the
//! check asserts only what the acts leave (each applied, the node's member count at each read). No assert macro (clippy.toml):
//! the check returns `Result<(), Failure>` (`support::failure`). Run with `--nocapture`.

use base::fact::FactValue;
use base::id::Uuid;
use base::text;
use engine::command::{Changing, Command, Declare, FactAsk, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::writer::Writer;
use fixture::lane::Lane;
use fixture::mounted::one;
use fixture::outcome::{ok, run};
use fixture::shared::{node_open, node_under};
use fixture::world::World;
use node::link::Beginning;
use node::member::Member;
use node::roster::Joined;
use record::fact::Stance;
use std::collections::BTreeSet;
use std::time::Instant;
use support::failure::Failure;
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::Shelf;

/// The members of the measured node: the count this measure chose, and states.
const MEMBERS: usize = 10_000;

/// The act ceiling's memberships (`transaction::ceiling::MEMBERSHIPS`), the width of each ceiling act and of the node's first act.
const CEILING: usize = transaction::ceiling::MEMBERSHIPS;

/// The units started beside the node's members: one for the single join, `CEILING` for the join at the ceiling.
const STARTED: usize = MEMBERS + CEILING + 1;

/// Starts sent in one act: within the start and fact ceilings, with margin.
const START_BATCH: usize = 400;

/// One read of the node's members: its time, and the rows the read returned (the node's own last row and one per member).
#[derive(Debug)]
struct ReadCost {
    micros: u128,
    members: usize,
}

/// The engine's own read of every member of `node`: `Walls::roster` over the node and one (node, member) pair per member, the
/// keyed read a member rule would make. Timed; each pair and the node are one select returning one last row.
async fn read_members(lane: &Lane, writer: &Writer, node: Uuid, members: &[Uuid]) -> Result<ReadCost, Failure> {
    let pairs: Vec<(Uuid, Member)> = members.iter().map(|unit| (node, Member::Record(*unit))).collect();
    let began = Instant::now();
    let roster = lane.walls.roster(writer, &[node], &pairs).await?;
    let micros = began.elapsed().as_micros();
    let held = match roster.members(node) {
        Joined::Ever(found) => found.len(),
        Joined::Never => 0,
    };
    Ok(ReadCost { micros, members: held })
}

/// One act, timed; it must be applied.
async fn act(writer: &Writer, command: Command, what: &str) -> Result<u128, Failure> {
    let began = Instant::now();
    ok(writer.apply(command).await, what)?;
    Ok(began.elapsed().as_micros())
}

/// The number of members a read saw is what the acts have left so far; the numbers are checked, not the times.
fn saw(cost: &ReadCost, want: usize, what: &str) -> Result<(), Failure> {
    if cost.members == want {
        Ok(())
    } else {
        Err(Failure::unequal("the members the roster returned", &want, &cost.members).within(what))
    }
}

fn reported(cost: &ReadCost, what: &str) -> Result<(), Failure> {
    let rows = cost.members.checked_add(1).ok_or_else(|| Failure::overflow("the count of rows read"))?;
    support::say!("member_read: {what}: read {rows} rows ({} members and the node's row) in {} us", cost.members, cost.micros);
    Ok(())
}

/// Starts every unit of `members`, in acts within the ceilings.
async fn started(world: &World, writer: &Writer, members: &[Starting]) -> Result<(), Failure> {
    let mut at: usize = 0;
    while at < STARTED {
        let end = at.checked_add(START_BATCH).ok_or_else(|| Failure::overflow("the end of a batch"))?.min(STARTED);
        let mut command = world.command("starts member units", Vec::new())?;
        for starting in members.get(at..end).ok_or_else(|| Failure::missing("members from this place to this one, of this many", &(at, end, members.len())))? {
            command = command.starting(starting.clone());
        }
        ok(writer.apply(command).await, "an act of member starts")?;
        at = end;
    }
    Ok(())
}

#[test]
fn measure_the_read_of_a_nodes_members_at_one_join_leave_and_state_move() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;

        // A kind of member with a state move of its own: it starts `active` and moves to `open` in one step, both states the node
        // kind names for a member, so the moved member still stands under the node's rules. Its state attribute is declared with
        // the kind.
        let state = base::id::issue();
        let body = Entity::new(state, "active", Sensitivity::NotSensitive, Access::Open)?.then("active", "open")?;
        let version = Shelf::<Entity>::of(world.project).declared("member", body)?.1;
        // The wall declares the state itself: a move names the version's attributes, and the wall's own standing declarations are the
        // only ones the judge reads for them (the list given to `moves_by` proves the version, it declares nothing in the wall).
        let state_declaration = FactDeclaration::parse(&state.to_string(), &world.state_limits)?;
        let declares_state = world.declaring("the wall declares the member kind's state")?.declaring(Declare::Fact(state_declaration.clone()));
        ok(writer.apply(declares_state).await, "the wall declares the member kind's state")?;
        let mut declared = world.covers()?;
        declared.push(state_declaration);
        let moving = world.moves_by(&version, &declared, "moves to the member kind").await?;
        ok(writer.apply(moving).await, "the wall moves to the member kind")?;

        let active = FactValue::text(text::parse("active")?)?;
        let moved = FactValue::text(text::parse("open")?)?;
        let mut members: Vec<Starting> = Vec::with_capacity(STARTED);
        for _unit in 0..STARTED {
            members.push(Starting::of_version(&version)?.stating(FactAsk::new(state, active.clone(), Stance::Assert)));
        }

        // Start every unit the node's members are, and the spares its single and ceiling joins take, in acts within the ceilings.
        started(&world, &writer, &members).await?;

        // The node, begun with its first members, then the rest joined in acts at the membership ceiling.
        let first = members.first().ok_or_else(|| Failure::missing("member to begin the node", &members))?;
        let begins = world.command("begins the node with its first members", Vec::new())?;
        let mut beginning = Beginning::by(world.wall, begins.transaction(), 0, first, node_under()?)?.stating(node_open()?);
        let first_width = CEILING.min(MEMBERS);
        for index in 1..first_width {
            beginning = beginning.with(members.get(index).ok_or_else(|| Failure::missing("member at this place, of this many", &(index, members.len())))?);
        }
        ok(writer.apply(begins.beginning(beginning.clone())).await, "the node is begun with its first members")?;
        let node = beginning;
        let mut at = first_width;
        while at < MEMBERS {
            let end = at.checked_add(CEILING).ok_or_else(|| Failure::overflow("the end of an act of joins"))?.min(MEMBERS);
            let mut command = world.command("members join", Vec::new())?;
            for index in at..end {
                command = command.joining(members.get(index).ok_or_else(|| Failure::missing("member at this place, of this many", &(index, members.len())))?, &node);
            }
            ok(writer.apply(command).await, "an act of joins at the ceiling")?;
            at = end;
        }
        support::say!("member_read: the node holds {MEMBERS} members; the act ceiling is {CEILING} memberships; {STARTED} units started");

        // The units the node holds, kept in step with each act; every read is of the node as it stands after the act, the state the
        // engine's own judge reads.
        let mut held: Vec<Uuid> = members.get(..MEMBERS).ok_or_else(|| Failure::unequal("the count of members, at least", &MEMBERS, &members.len()))?.iter().map(Starting::unit).collect();
        let node_id = node.id();

        // One join: add one, then read every member.
        let spare = members.get(MEMBERS).ok_or_else(|| Failure::missing("spare for the single join, among this many", &members.len()))?;
        support::say!("member_read: one join: act {} us", act(&writer, world.command("one member joins", Vec::new())?.joining(spare, &node), "one join").await?);
        held.push(spare.unit());
        let cost = read_members(&lane, &writer, node_id, &held).await?;
        saw(&cost, held.len(), "the single join")?;
        reported(&cost, "one join")?;

        // One leave: remove one, then read every member.
        let leaving = members.first().ok_or_else(|| Failure::missing("member to leave, among this many", &members.len()))?;
        support::say!("member_read: one leave: act {} us", act(&writer, world.command("one member leaves", Vec::new())?.leaving(leaving, &node), "one leave").await?);
        held.retain(|unit| *unit != leaving.unit());
        let cost = read_members(&lane, &writer, node_id, &held).await?;
        saw(&cost, held.len(), "the single leave")?;
        reported(&cost, "one leave")?;

        // One state move: move one member's state, then read every member.
        let second = members.get(1).ok_or_else(|| Failure::missing("member to move, among this many", &members.len()))?;
        let change = Changing::new(second.unit()).stating(FactAsk::new(state, moved.clone(), Stance::Assert));
        support::say!("member_read: one state move: act {} us", act(&writer, world.command("one member moves state", Vec::new())?.changing(change), "one state move").await?);
        let cost = read_members(&lane, &writer, node_id, &held).await?;
        saw(&cost, held.len(), "the single state move")?;
        reported(&cost, "one state move")?;

        // The same at the act ceiling: acts carrying `CEILING` joins, leaves and state moves, each followed by the read of every member.
        let spare_from = MEMBERS.checked_add(1).ok_or_else(|| Failure::overflow("the place of a member"))?;
        let spare_to = spare_from.checked_add(CEILING).ok_or_else(|| Failure::overflow("the place of a member"))?;
        let mut join = world.command("members join at the ceiling", Vec::new())?;
        for index in spare_from..spare_to {
            let spare = members.get(index).ok_or_else(|| Failure::missing("member at this place, of this many", &(index, members.len())))?;
            join = join.joining(spare, &node);
            held.push(spare.unit());
        }
        support::say!("member_read: join at the ceiling ({CEILING} memberships): act {} us", act(&writer, join, "a join at the ceiling").await?);
        let cost = read_members(&lane, &writer, node_id, &held).await?;
        saw(&cost, held.len(), "the join at the ceiling")?;
        reported(&cost, "join at the ceiling")?;

        let leave_from = MEMBERS.checked_sub(CEILING).ok_or_else(|| Failure::overflow("the members less the ceiling"))?;
        let mut going: BTreeSet<Uuid> = BTreeSet::new();
        let mut leave = world.command("members leave at the ceiling", Vec::new())?;
        for index in leave_from..MEMBERS {
            let member = members.get(index).ok_or_else(|| Failure::missing("member at this place, of this many", &(index, members.len())))?;
            leave = leave.leaving(member, &node);
            let _new = going.insert(member.unit());
        }
        support::say!("member_read: leave at the ceiling ({CEILING} memberships): act {} us", act(&writer, leave, "a leave at the ceiling").await?);
        held.retain(|unit| !going.contains(unit));
        let cost = read_members(&lane, &writer, node_id, &held).await?;
        saw(&cost, held.len(), "the leave at the ceiling")?;
        reported(&cost, "leave at the ceiling")?;

        let move_to = MEMBERS.checked_add(CEILING).ok_or_else(|| Failure::overflow("the place of a member"))?;
        let mut state_act = world.command("members move state at the ceiling", Vec::new())?;
        for index in MEMBERS..move_to {
            let unit = members.get(index).ok_or_else(|| Failure::missing("member at this place, of this many", &(index, members.len())))?.unit();
            state_act = state_act.changing(Changing::new(unit).stating(FactAsk::new(state, moved.clone(), Stance::Assert)));
        }
        support::say!("member_read: state move at the ceiling ({CEILING} moves): act {} us", act(&writer, state_act, "a state move at the ceiling").await?);
        let cost = read_members(&lane, &writer, node_id, &held).await?;
        saw(&cost, held.len(), "the state move at the ceiling")?;
        reported(&cost, "state move at the ceiling")?;

        Ok(())
    })
}
