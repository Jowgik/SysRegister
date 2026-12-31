//! A node version's leaf is in `Domain::Node` (`crates/base/src/leaf.rs`); a leaf already written sits in
//! `Domain::Record` under the text tag `node`, the stopgap row 70 replaces (docs/defects.md row 70). This proves both
//! forms read back, and a leaf that is neither form is refused with `NodeLeafMismatch` (JG1003).

use base::id::Uuid;
use base::leaf::{Domain, Field};
use base::mark::Read;
use node::refusal::Refusal;
use node::{FactRow, Header, Node, VersionRow};
use record::start::Under;
use support::failure::Failure;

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

fn made_leaf(domain: &Domain, fields: &[Field<'_>]) -> Result<[u8; 32], base::refusal::Refusal> {
    domain.leaf(fields)
}

fn reads(wall: Uuid, id: Uuid, under: &Under, tx: Uuid, time: i64, want: [u8; 32]) -> Result<(), Failure> {
    let header = Header::<Read>::stored(wall, id, under.clone());
    let version = VersionRow::<Read>::stored(wall, id, 1, tx, time, want)?;
    let node = Node::assemble(header, version, Vec::<FactRow<Read>>::new())?;
    if node.leaf() == want {
        Ok(())
    } else {
        Err(Failure::unequal("the assembled leaf", &want, &node.leaf()))
    }
}

#[test]
fn correct_a_node_leaf_reads_in_the_node_domain_and_in_the_record_form_it_replaces() -> Result<(), Failure> {
    let (wall, id, tx) = (Uuid::from_u128(1), Uuid::from_u128(2), Uuid::from_u128(3));
    let time = 0;
    let under = Under::of("act", 1)?;

    let node_leaf = made_leaf(&Domain::Node, &node_fields(wall, id, &under, tx, time))?;
    let record_leaf = made_leaf(&Domain::Record, &record_fields(wall, id, &under, tx, time))?;
    if node_leaf == record_leaf {
        return Err(Failure::missing("difference between the leaf of the node domain and of the record form", &node_leaf));
    }

    for (what, stored) in [("the node domain", node_leaf), ("the record form", record_leaf)] {
        reads(wall, id, &under, tx, time, stored).map_err(|failure| failure.within(what))?;
    }

    let wrong = made_leaf(&Domain::Node, &node_fields(wall, id, &under, tx, time + 1))?;
    let header = Header::<Read>::stored(wall, id, under.clone());
    let version = VersionRow::<Read>::stored(wall, id, 1, tx, time, wrong)?;
    match Node::assemble(header, version, Vec::<FactRow<Read>>::new()) {
        Err(Refusal::NodeLeafMismatch) => Ok(()),
        other => Err(Failure::unrefused(&Refusal::NodeLeafMismatch, &other).within("a leaf of another time")),
    }
}
