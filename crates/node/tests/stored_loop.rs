//! The one detector of a stored nesting loop (graph.rs `Roster::walk`, `Walk::loops_at_start`; docs/design.md section 2,
//! "Nesting is acyclic"; founder-rulings.md#place, "A"): `Roster::from_latest` names the nodes whose stored members form a
//! loop, so the load path holds them out while the rest of the roster stands. A loop no act formed is the case (hand-written
//! rows, an old backup, an older writer's bug): the engine's own writes refuse one (`Roster::admit`, `NodeLoop`).

use base::id::Uuid;
use base::mark::Read;
use node::change::{Change, Numbered, Step};
use node::member::Member;
use node::refusal::Refusal;
use node::roster::Roster;
use support::failure::Failure;

fn stored(wall: Uuid, node: Uuid, member: Uuid) -> Result<Change<Read>, Refusal> {
    Change::stored(wall, Uuid::from_u128(9), 1, Numbered::of(Member::Node(member), node, Step::Join, 1, 1, 1), [0; 32])
}

fn roster(wall: Uuid, rows: &[Change<Read>]) -> Result<Roster, Refusal> {
    Roster::from_latest(wall, rows)
}

#[track_caller]
fn want_looped(what: &str, roster: &Roster, want: &[Uuid]) -> Result<(), Failure> {
    let got: Vec<Uuid> = roster.looped().iter().copied().collect();
    if got == want { Ok(()) } else { Err(Failure::unequal("the looped nodes", want, &got).within(what)) }
}

#[track_caller]
fn want_loop_of(what: &str, roster: &Roster, node: Uuid, want: bool) -> Result<(), Failure> {
    let got = roster.loops_among(&std::collections::BTreeSet::from([node]));
    if got == want { Ok(()) } else { Err(Failure::unequal("loops_among", &want, &got).within(what)) }
}

#[test]
fn correct_a_roster_names_the_nodes_whose_stored_members_form_a_loop() -> Result<(), Failure> {
    let wall = Uuid::from_u128(1);
    let (a, b, c) = (Uuid::from_u128(2), Uuid::from_u128(3), Uuid::from_u128(4));

    // A tree is no loop: b is inside a, c is inside b.
    let tree = roster(wall, &[stored(wall, a, b)?, stored(wall, b, c)?])?;
    want_looped("a tree", &tree, &[])?;

    // A node inside itself is a loop of one.
    let own = roster(wall, &[stored(wall, a, a)?])?;
    want_looped("a node inside itself", &own, &[a])?;

    // a is inside b and b is inside a: a loop of two, both named.
    let two = roster(wall, &[stored(wall, a, b)?, stored(wall, b, a)?])?;
    want_looped("a loop of two", &two, &[a, b])?;
    want_loop_of("a looped node", &two, a, true)?;
    want_loop_of("the other looped node", &two, b, true)?;
    want_loop_of("a node no row joins", &two, c, false)?;
    Ok(())
}

#[test]
fn correct_a_node_inside_a_loop_is_not_on_it() -> Result<(), Failure> {
    let wall = Uuid::from_u128(1);
    let (a, b, inside) = (Uuid::from_u128(2), Uuid::from_u128(3), Uuid::from_u128(4));
    // a <-> b, and `inside` is a member of a.
    let roster = roster(wall, &[stored(wall, a, b)?, stored(wall, b, a)?, stored(wall, a, inside)?])?;
    want_looped("a node inside a loop", &roster, &[a, b])?;
    want_loop_of("a node inside a loop", &roster, inside, false)?;
    // Its walk meets the loop above it, but it is not on the loop itself.
    let from_inside = roster.walk(inside, 3)?;
    if from_inside.shape() != node::graph::Shape::Looped || from_inside.loops_at_start() {
        return Err(Failure::unequal("the walk of a node inside a loop: its shape, and whether it starts on the loop", &(node::graph::Shape::Looped, false), &(from_inside.shape(), from_inside.loops_at_start())));
    }
    let on = roster.walk(a, 3)?;
    if !on.loops_at_start() {
        return Err(Failure::unequal("whether a looped node's walk enters it again", &true, &on.loops_at_start()));
    }
    Ok(())
}
