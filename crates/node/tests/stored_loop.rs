//! The one detector of a stored nesting loop (graph.rs `Roster::walk`, `Walk::loops_at_start`; docs/design.md section 2,
//! "Nesting is acyclic"; founder-rulings.md#place, "A"): `Roster::from_latest` names the nodes whose stored members form a
//! loop, so the load path holds them out while the rest of the roster stands. A loop no act formed is the case (hand-written
//! rows, an old backup, an older writer's bug): the engine's own writes refuse one (`Roster::admit`, `NodeLoop`).

use base::id::Uuid;
use base::mark::Read;
use node::change::{Change, Numbered, Step};
use node::member::Member;
use node::roster::Roster;

fn stored(wall: Uuid, node: Uuid, member: Uuid) -> Result<Change<Read>, String> {
    Change::stored(wall, Uuid::from_u128(9), 1, Numbered::of(Member::Node(member), node, Step::Join, 1, 1, 1), [0; 32])
        .map_err(|refusal| format!("a stored row refused: {refusal:?}"))
}

fn roster(wall: Uuid, rows: Vec<Change<Read>>) -> Result<Roster, String> {
    Roster::from_latest(wall, &rows).map_err(|refusal| format!("the roster refused: {refusal:?}"))
}

fn want_looped(what: &str, roster: &Roster, want: &[Uuid]) -> Result<(), String> {
    let got: Vec<Uuid> = roster.looped().iter().copied().collect();
    if got == want { Ok(()) } else { Err(format!("{what}: the looped nodes are {got:?}, not {want:?}")) }
}

fn want_loop_of(what: &str, roster: &Roster, node: Uuid, want: bool) -> Result<(), String> {
    let got = roster.loops_among(&std::collections::BTreeSet::from([node]));
    if got == want { Ok(()) } else { Err(format!("{what}: loops_among says {got}, not {want}")) }
}

#[test]
fn correct_a_roster_names_the_nodes_whose_stored_members_form_a_loop() -> Result<(), String> {
    let wall = Uuid::from_u128(1);
    let (a, b, c) = (Uuid::from_u128(2), Uuid::from_u128(3), Uuid::from_u128(4));

    // A tree is no loop: b is inside a, c is inside b.
    let tree = roster(wall, vec![stored(wall, a, b)?, stored(wall, b, c)?])?;
    want_looped("a tree", &tree, &[])?;

    // A node inside itself is a loop of one.
    let own = roster(wall, vec![stored(wall, a, a)?])?;
    want_looped("a node inside itself", &own, &[a])?;

    // a is inside b and b is inside a: a loop of two, both named.
    let two = roster(wall, vec![stored(wall, a, b)?, stored(wall, b, a)?])?;
    want_looped("a loop of two", &two, &[a, b])?;
    want_loop_of("a looped node", &two, a, true)?;
    want_loop_of("the other looped node", &two, b, true)?;
    want_loop_of("a node no row joins", &two, c, false)?;
    Ok(())
}

#[test]
fn correct_a_node_inside_a_loop_is_not_on_it() -> Result<(), String> {
    let wall = Uuid::from_u128(1);
    let (a, b, inside) = (Uuid::from_u128(2), Uuid::from_u128(3), Uuid::from_u128(4));
    // a <-> b, and `inside` is a member of a.
    let roster = roster(wall, vec![stored(wall, a, b)?, stored(wall, b, a)?, stored(wall, a, inside)?])?;
    want_looped("a node inside a loop", &roster, &[a, b])?;
    want_loop_of("a node inside a loop", &roster, inside, false)?;
    // Its walk meets the loop above it, but it is not on the loop itself.
    let walk = roster.walk(inside, 3).map_err(|refusal| format!("the walk refused: {refusal:?}"))?;
    if walk.shape() != node::graph::Shape::Looped || walk.loops_at_start() {
        return Err(String::from("a node inside a loop: its walk must meet the loop but not start on it"));
    }
    let on = roster.walk(a, 3).map_err(|refusal| format!("the walk refused: {refusal:?}"))?;
    if !on.loops_at_start() {
        return Err(String::from("a looped node's walk did not enter it again"));
    }
    Ok(())
}
