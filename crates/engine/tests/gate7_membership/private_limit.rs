//! The begun node's facts, not only the changed node's: a sensitive limit stated when a node begins reaches `node_facts` sealed,
//! and the same limit stated under a kind that does not mark it is seen. The control's row is required to stand, so the sealed
//! case cannot pass by writing no row at all.

use crate::checks::imaged;
use crate::common::{lane, run, World};
use crate::fixture::{rules_kind, Attrs, Scene};
use support::failure::Failure;
use unit::records::Sensitivity;

/// The same limit is stated under a kind that does not mark it, whose printed value must stand in the node's `node_facts` row
/// (the control is seen), and under the sensitive kind, whose plaintext must not (the row is sealed). Each mark is a fresh world,
/// so each limit attribute is its own, and the row of each node's limit is required to exist.
#[test]
fn private_a_sensitive_limit_stated_at_a_nodes_beginning_is_absent_from_node_facts_and_the_control_is_seen() -> Result<(), Failure> {
    run(async {
        let lane = lane().await?;
        let limit = 31337_i64;
        let plain = format!("Number({limit})");
        let mut rows = Vec::new();
        let mut seen = Vec::new();
        for mark in [Sensitivity::NotSensitive, Sensitivity::Sensitive] {
            let world = World::generic();
            let attrs = Attrs::of(&world);
            let scene = Box::pin(Scene::open(&lane, world, attrs.clone(), &[rules_kind(&attrs, mark)?], 1)).await?;
            let member = scene.started("a", 2).await?;
            let (begin, node) = scene.begins(1, "open", &[&member], Some(limit), None)?;
            scene.applies(begin, "a node begins").await?;
            let image = imaged(&lane, &scene).await?;
            let node_id = node.id().to_string();
            let attribute = scene.attrs.limit.to_string();
            let limit_rows: Vec<&String> = image.node_facts.iter().filter(|row| row.contains(&node_id) && row.contains(&attribute)).collect();
            rows.push(limit_rows.len());
            seen.push(limit_rows.iter().any(|row| row.contains(&plain)));
        }
        match (rows.as_slice(), seen.as_slice()) {
            (&[1, 1], &[true, false]) => Ok(()),
            // The control's row is not found, so this check cannot see plaintext.
            (&[0, _], _) => Err(Failure::missing("node_facts row of the unmarked limit, the control,", &rows)),
            // The sensitive limit's row is not found, so its absence would prove nothing.
            (&[_, 0], _) => Err(Failure::missing("node_facts row of the sensitive limit", &rows)),
            other => Err(Failure::unequal("the node_facts rows of the unmarked and the sensitive limit, and whether each holds the plaintext", &([1_i32, 1_i32], [true, false]), &other)),
        }
    })
}
