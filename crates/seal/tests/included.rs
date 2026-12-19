//! A leaf sealed by an earlier block is included in a later head (docs/design/as-of.md, point 4: "the path proving the row is
//! included in it"). `Intact::included` holds the block that sealed the leaf and the head together, both of the chain the
//! verifier found intact, the sealing number at or below the head's. Correct (the proof reaches the sealing block's root, never
//! the head's), audited (a chain not intact gives no `Included`), and each refusal beside a good case. Tests use no assert macro
//! (clippy.toml): each returns `Result<(), String>`.

use base::id::{self, Uuid};
use seal::block::Stored;
use seal::leaves::Leaves;
use seal::publish::Publication;
use seal::refusal::Refusal;
use seal::table::Table;
use seal::tip::Tip;
use seal::tree::{Proof, Tree};
use seal::verify::{Chain, Intact, Verdict};
use seal::written::Written;

/// One block's leaves in the versions table.
fn leaves_of(leaves: &[[u8; 32]]) -> Result<Leaves, String> {
    Leaves::parse(leaves.to_vec()).map_err(|refusal| format!("leaves refused: {refusal:?}"))
}

/// A wall's blocks, one commit for each entry of `commits` (the leaves it wrote in the versions table), as the stored chain.
fn stored_chain(wall: Uuid, commits: &[Vec<[u8; 32]>]) -> Result<Vec<Stored>, String> {
    let mut tip = Tip::new(wall);
    let mut stored = Vec::new();
    for leaves in commits {
        let (block, next) = tip.seal(&Written::of(Table::UnitVersions, leaves_of(leaves)?), [0_u8; 32]).map_err(|refusal| format!("a block refused: {refusal:?}"))?;
        stored.push(block.stored());
        tip = next;
    }
    Ok(stored)
}

/// The chain the verifier finds intact over `commits`.
fn intact_over(wall: Uuid, commits: &[Vec<[u8; 32]>]) -> Result<Intact, String> {
    match Chain::of(wall, stored_chain(wall, commits)?).intact(&Publication::Nothing).map_err(|refusal| format!("the chain refused: {refusal:?}"))? {
        Verdict::Intact(intact) => Ok(intact),
        Verdict::Tampered(report) => Err(format!("an untouched chain found tampered: {report:?}")),
    }
}

/// The proof of the leaf at `index` among `leaves`, in the block that wrote them.
fn proof_of(leaves: &[[u8; 32]], index: usize) -> Result<Proof, String> {
    Tree::build(&leaves_of(leaves)?).and_then(|tree| tree.proof(index)).map_err(|refusal| format!("a proof refused: {refusal:?}"))
}

fn commits() -> Vec<Vec<[u8; 32]>> {
    vec![vec![[1_u8; 32], [2_u8; 32]], vec![[3_u8; 32]], vec![[4_u8; 32], [5_u8; 32], [6_u8; 32]]]
}

fn refused<T: std::fmt::Debug>(what: &str, got: Result<T, Refusal>, want: Refusal, code: &str) -> Result<(), String> {
    match got {
        Err(refusal) if refusal == want && refusal.code() == code => Ok(()),
        other => Err(format!("{what}: want {want:?} ({code}), got {other:?}")),
    }
}

#[test]
fn correct_a_leaf_sealed_in_an_earlier_block_is_proven_under_a_later_head() -> Result<(), String> {
    let chain = intact_over(id::issue(), &commits())?;
    let included = chain.included(1, 3).map_err(|refusal| format!("block 1 under head 3 refused: {refusal:?}"))?;
    if included.sealing().sequence() != 1 || included.head().sequence() != 3 {
        return Err(format!("want sealing 1 under head 3, got {} under {}", included.sealing().sequence(), included.head().sequence()));
    }
    let proof = proof_of(&[[1_u8; 32], [2_u8; 32]], 1)?;
    included.proves(&Table::UnitVersions, [2_u8; 32], &proof).map_err(|refusal| format!("a leaf block 1 sealed refused under head 3: {refusal:?}"))
}

#[test]
fn correct_a_leaf_the_sealing_block_did_not_write_is_refused_under_the_head() -> Result<(), String> {
    let chain = intact_over(id::issue(), &commits())?;
    let included = chain.included(1, 3).map_err(|refusal| format!("block 1 under head 3 refused: {refusal:?}"))?;
    let proof = proof_of(&[[1_u8; 32], [2_u8; 32]], 0)?;
    refused("a leaf of block 3 offered with block 1's proof", included.proves(&Table::UnitVersions, [4_u8; 32], &proof), Refusal::ProofDoesNotReachRoot, "JG714")
}

#[test]
fn correct_a_block_is_held_under_itself_as_head() -> Result<(), String> {
    let chain = intact_over(id::issue(), &commits())?;
    let included = chain.included(3, 3).map_err(|refusal| format!("block 3 under head 3 refused: {refusal:?}"))?;
    let proof = proof_of(&[[4_u8; 32], [5_u8; 32], [6_u8; 32]], 2)?;
    included.proves(&Table::UnitVersions, [6_u8; 32], &proof).map_err(|refusal| format!("a leaf the head itself sealed refused: {refusal:?}"))
}

#[test]
fn correct_a_block_above_the_head_is_refused() -> Result<(), String> {
    let chain = intact_over(id::issue(), &commits())?;
    refused("block 3 under head 1", chain.included(3, 1), Refusal::SealedAfterHead, "JG745")
}

#[test]
fn correct_a_block_the_chain_does_not_hold_is_refused() -> Result<(), String> {
    let chain = intact_over(id::issue(), &commits())?;
    refused("sealing block 9", chain.included(9, 3), Refusal::BlockNotInChain, "JG744")?;
    refused("head 9", chain.included(1, 9), Refusal::BlockNotInChain, "JG744")?;
    refused("sealing block 0", chain.included(0, 3), Refusal::BlockNotInChain, "JG744")
}

#[test]
fn audited_a_chain_with_a_block_removed_is_no_intact_chain_so_holds_no_block_under_a_head() -> Result<(), String> {
    let wall = id::issue();
    let stored: Vec<Stored> = stored_chain(wall, &commits())?.into_iter().filter(|block| block.sequence() != 2).collect();
    match Chain::of(wall, stored).intact(&Publication::Nothing).map_err(|refusal| format!("the chain refused: {refusal:?}"))? {
        Verdict::Tampered(_report) => Ok(()),
        Verdict::Intact(_intact) => Err(String::from("a chain with block 2 removed was found intact")),
    }
}
