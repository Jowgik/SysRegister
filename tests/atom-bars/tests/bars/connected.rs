//! Connected (bar 4) for the action and node atoms, and the record unit's place at its act's node. The units of one act meet at
//! its node (design.md section 3), so a record unit an act starts or changes is a member
//! of that node (founder-rulings.md#the-test, 2026-11-07: "if a core unit do value/fact change without node and transaction -
//! not connected"). No row is built outside the engine here (founder, 2026-11-12: "no direct row write. go through engine"):
//! the five checks that inserted an action, a membership or a node fact naming no node, trigger or member, and waited for the
//! table's own reference (SQLSTATE 23503), are not in this file, because the engine issues every id a row names and no typed
//! call can name one it did not write. The reference columns are steps 27 and 28 of the schema.

use crate::common::{Failure, World, acts, applied, one, run};
use node::member::Member;

#[test]
fn connected_a_record_unit_an_act_starts_or_changes_meets_at_the_acts_node() -> Result<(), Failure> {
    run(async {
        let mut world = World::new();
        let (lane, writer) = one(&mut world).await?;
        let (start, unit) = world.start()?;
        let began = applied(writer.apply(start).await, "a start")?;
        let changed = applied(writer.apply(world.change(unit, &world.holder()?, 2)?).await, "a change")?;
        let held = acts(&lane.walls, &writer).await?;
        for (done, what) in [(&began, "the start"), (&changed, "the change")] {
            // The members of an act node are derived from the rows of its transaction (design.md section 3), read through the engine.
            let node = held.act_nodes.iter().find(|row| row.transaction() == done.transaction()).map(action::node::Row::node).ok_or_else(|| Failure::missing("node row of the act", &done.transaction()).within(what))?;
            let members = lane.walls.act_members(&writer, node).await?;
            if !members.contains(&Member::Record(unit)) {
                return Err(Failure::missing("unit whose value the act moved among the members of the act's node", &members).within(what));
            }
        }
        Ok(())
    })
}
