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

pub(super) fn version_leaf(unit: Uuid, number: i64, at: i64, leaf: [u8; 32]) -> Result<VersionRow<ReadMark>, String> {
    VersionRow::stored(id::issue(), unit, number, id::issue(), at, leaf).map_err(|refusal| format!("a version refused: {refusal:?}"))
}

/// A wall's chain of one block, found intact, that block sealing one unit-version `leaf`, and that leaf's proof in the
/// block's versions table. The block is block 1; a test gives its commit time (`Commit::of(1, time)`).
pub(super) fn chain_with(leaf: [u8; 32]) -> Result<(Intact, Proof), String> {
    let leaves = Leaves::of(leaf, Vec::new());
    let written = Written::of(Table::UnitVersions, leaves.clone());
    let wall = id::issue();
    let (block, _tip) = Tip::new(wall).seal(&written, [0_u8; 32]).map_err(|refusal| format!("a block refused: {refusal:?}"))?;
    let chain = match Chain::of(wall, vec![block.stored()]).intact(&Publication::Nothing).map_err(|refusal| format!("a chain refused: {refusal:?}"))? {
        Verdict::Intact(intact) => intact,
        Verdict::Tampered(report) => return Err(format!("an untouched chain found tampered: {report:?}")),
    };
    let tree = Tree::build(&leaves).map_err(|refusal| format!("a tree refused: {refusal:?}"))?;
    let proof = tree.proof(0).map_err(|refusal| format!("a proof refused: {refusal:?}"))?;
    Ok((chain, proof))
}
