//! The sealed chain the unit tests of the dated reads prove against.

use base::id::{self, Uuid};
use base::mark::Read as ReadMark;
use record::state::VersionRow;
use seal::leaves::Leaves;
use seal::publish::Publication;
use seal::table::Table;
use seal::tip::Tip;
use seal::tree::{Proof, Tree};
use seal::verify::{Chain, Intact, Verdict};
use seal::written::Written;
use support::failure::Failure;

pub(super) fn version_leaf(unit: Uuid, number: i64, at: i64, leaf: [u8; 32]) -> Result<VersionRow<ReadMark>, Failure> {
    Ok(VersionRow::stored(id::issue(), unit, number, id::issue(), at, leaf)?)
}

/// A wall's chain of one block, found intact, that block sealing one unit-version `leaf`, and that leaf's proof in the
/// block's versions table. The block is block 1; a test gives its commit time (`Commit::of(1, time)`).
pub(super) fn chain_with(leaf: [u8; 32]) -> Result<(Intact, Proof), Failure> {
    let leaves = Leaves::of(leaf, Vec::new());
    let written = Written::of(Table::UnitVersions, leaves.clone());
    let wall = id::issue();
    let (block, _tip) = Tip::new(wall).seal(&written, [0_u8; 32])?;
    let chain = match Chain::of(wall, vec![block.stored()]).intact(&Publication::Nothing)? {
        Verdict::Intact(intact) => intact,
        Verdict::Tampered(report) => return Err(Failure::unequal("the verdict on an untouched chain", &"intact", &report)),
    };
    let tree = Tree::build(&leaves)?;
    let proof = tree.proof(0)?;
    Ok((chain, proof))
}
