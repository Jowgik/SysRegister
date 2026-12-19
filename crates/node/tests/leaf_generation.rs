//! A node version's leaf is in `Domain::Node` (`crates/base/src/leaf.rs`); a leaf already written sits in
//! `Domain::Record` under the text tag `node`, the stopgap row 70 replaces (docs/defects.md row 70). This proves both
//! forms read back, and a leaf that is neither form is refused with `NodeLeafMismatch` (JG1003).

use base::id::Uuid;
use base::leaf::{Domain, Field};
use base::mark::Read;
use node::refusal::Refusal;
use node::{FactRow, Header, Node, VersionRow};
use record::start::Under;

const LEGACY_TAG: &str = "node";

fn node_fields(wall: Uuid, id: Uuid, under: &Under, tx: Uuid, time: i64) -> Vec<Field<'_>> {
    vec![
        Field::Absent,
        Field::Id(wall),
        Field::Id(id),
        Field::Text(under.name().into()),
        Field::Int(under.version()),
        Field::Int(1),
        Field::Id(tx),
        Field::Time(time),
        Field::Int(0),
    ]
}

fn record_fields(wall: Uuid, id: Uuid, under: &Under, tx: Uuid, time: i64) -> Vec<Field<'_>> {
    vec![
        Field::Absent,
        Field::Text(LEGACY_TAG.into()),
        Field::Id(wall),
        Field::Id(id),
        Field::Text(under.name().into()),
        Field::Int(under.version()),
        Field::Int(1),
        Field::Id(tx),
        Field::Time(time),
        Field::Int(0),
    ]
}

fn made_leaf(domain: Domain, fields: &[Field<'_>]) -> Result<[u8; 32], String> {
    domain.leaf(fields).map_err(|refusal| format!("a leaf refused: {refusal:?}"))
}

fn reads(wall: Uuid, id: Uuid, under: &Under, tx: Uuid, time: i64, want: [u8; 32]) -> Result<(), String> {
    let header = Header::<Read>::stored(wall, id, under.clone());
    let version = VersionRow::<Read>::stored(wall, id, 1, tx, time, want).map_err(|refusal| format!("a version refused: {refusal:?}"))?;
    let node = Node::assemble(header, version, Vec::<FactRow<Read>>::new()).map_err(|refusal| format!("the node refused: {refusal:?}"))?;
    if node.leaf() == want {
        Ok(())
    } else {
        Err(String::from("the assembled leaf is not the stored one"))
    }
}

#[test]
fn correct_a_node_leaf_reads_in_the_node_domain_and_in_the_record_form_it_replaces() -> Result<(), String> {
    let (wall, id, tx) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3));
    let time = 0;
    let under = Under::of("act", 1).map_err(|refusal| format!("the kind refused: {refusal:?}"))?;

    let node_leaf = made_leaf(Domain::Node, &node_fields(wall, id, &under, tx, time))?;
    let record_leaf = made_leaf(Domain::Record, &record_fields(wall, id, &under, tx, time))?;
    if node_leaf == record_leaf {
        return Err(String::from("the node domain and the record form gave one leaf"));
    }

    for (what, stored) in [("the node domain", node_leaf), ("the record form", record_leaf)] {
        reads(wall, id, &under, tx, time, stored).map_err(|why| format!("{what}: {why}"))?;
    }

    let wrong = made_leaf(Domain::Node, &node_fields(wall, id, &under, tx, time + 1))?;
    let header = Header::<Read>::stored(wall, id, under.clone());
    let version = VersionRow::<Read>::stored(wall, id, 1, tx, time, wrong).map_err(|refusal| format!("a version refused: {refusal:?}"))?;
    match Node::assemble(header, version, Vec::<FactRow<Read>>::new()) {
        Err(Refusal::NodeLeafMismatch) => Ok(()),
        other => Err(format!("a leaf of another time: want NodeLeafMismatch (JG1003), got {other:?}")),
    }
}
