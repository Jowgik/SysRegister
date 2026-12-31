//! How a wall's last sealed block stands to the head anchored for it (design.md:161-162: "Tag or head mismatch" and "Store
//! rolled back | Detected against the anchored head"; `seal::head::Standing`). One source, the anchored head: a block below it
//! is a rollback, a block past it or at its number with another head is a mismatch, and a block at its number with its head is
//! matched. No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

use base::id::{self, Uuid};
use base::leaf::{Domain, Field};
use seal::block::Block;
use seal::head::{Head, Standing};
use seal::leaves::Leaves;
use seal::publish::Publication;
use seal::refusal::Refusal;
use seal::table::Table;
use seal::tip::{Last, Tip};
use seal::wall_root::WallRoot;
use seal::written::Written;
use sealer::signing::Sealer;
use support::failure::Failure;

#[track_caller]
fn fine<T>(what: &str, got: Result<T, Refusal>) -> Result<T, Failure> {
    match got {
        Ok(made) => Ok(made),
        Err(refusal) => Err(Failure::from(refusal).within(what)),
    }
}

fn leaf(number: i64) -> Result<[u8; 32], base::refusal::Refusal> {
    Domain::Record.leaf(&[Field::Int(number)])
}

/// Commits 1 to `commits` of `wall`, in order.
fn history(wall: Uuid, commits: i64) -> Result<Vec<Block>, Failure> {
    let root = fine("an empty wall's root", WallRoot::new())?.root();
    let mut tip = Tip::new(wall);
    let mut blocks = Vec::new();
    for commit in 1..=commits {
        let past = || Failure::overflow("the number of a commit's leaf");
        let base = commit.checked_mul(2).ok_or_else(past)?;
        let leaves = fine("leaves", Leaves::parse(vec![leaf(base)?, leaf(base.checked_add(1).ok_or_else(past)?)?]))?;
        let (block, next) = fine("a block", tip.seal(&Written::of(Table::Transactions, leaves), root))?;
        tip = next;
        blocks.push(block);
    }
    Ok(blocks)
}

/// The publication of `block` as the sealer signs it.
fn anchored(sealer: &Sealer, block: &Block) -> Result<Publication, Failure> {
    let signed = fine("a signed head", sealer.sign(&Head::of(block)))?;
    Ok(Publication::Latest(fine("the head's signature", signed.published(&sealer.key()))?))
}

#[track_caller]
fn matched(what: &'static str, got: &Standing, want: &Standing) -> Result<(), Failure> {
    if got == want { Ok(()) } else { Err(Failure::unequal(what, want, got)) }
}

#[test]
fn correct_a_store_at_the_head_is_matched_and_a_store_behind_it_is_detected() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = history(wall, 2)?;
    let sealer = Sealer::for_wall(wall, [7_u8; 32]);
    let second = blocks.get(1).ok_or_else(|| Failure::missing("second block", &blocks))?;
    let first = blocks.first().ok_or_else(|| Failure::missing("first block", &blocks))?;
    let publication = anchored(&sealer, second)?;
    matched("the store at the head", &publication.standing(Last::Sealed { sequence: 2, head: second.head() }), &Standing::Matched)?;
    matched("the store one commit behind the head", &publication.standing(Last::Sealed { sequence: 1, head: first.head() }), &Standing::Behind)?;
    matched("a store holding no block where a head is anchored", &publication.standing(Last::Nothing), &Standing::Behind)
}

#[test]
fn correct_a_store_ahead_of_the_head_or_at_its_number_with_another_head_is_a_mismatch() -> Result<(), Failure> {
    let wall = id::issue();
    let blocks = history(wall, 2)?;
    let sealer = Sealer::for_wall(wall, [7_u8; 32]);
    let first = blocks.first().ok_or_else(|| Failure::missing("first block", &blocks))?;
    let second = blocks.get(1).ok_or_else(|| Failure::missing("second block", &blocks))?;
    let publication = anchored(&sealer, first)?;
    matched("the store one commit ahead of the head", &publication.standing(Last::Sealed { sequence: 2, head: second.head() }), &Standing::Mismatch)?;
    matched("the store at the head's number with another head", &publication.standing(Last::Sealed { sequence: 1, head: second.head() }), &Standing::Mismatch)?;
    matched("nothing anchored, a store stored", &Publication::Nothing.standing(Last::Sealed { sequence: 1, head: first.head() }), &Standing::Matched)
}
