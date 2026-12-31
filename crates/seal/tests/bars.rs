//! The seal against the bars that need no database (founder-rulings.md#hash-and-seal): correct
//! (the tree's RFC 6962 shape and proofs, each refusal beside a good case), deterministic (the same leaves in the same
//! order give the same head, any change gives another), immutable and audited (each tampering named exactly, never
//! "nothing found" for an attacked commit). Each check names its bar and asserts the exact refusal or finding. Tests use
//! no assert macro (clippy.toml): each returns `Result<(), Failure>`. The speed and memory check is `speed_memory.rs`.

use seal::block::{Entry, Previous, Stored};
use support::failure::Failure;
use support::row::{good, want};
use seal::count;
use seal::head::SignedHead;
use seal::leaves::Leaves;
use seal::publish::{Publication, Published};
use seal::refusal::Refusal;
use seal::row::Row as _;
use seal::sequence;
use seal::table::Table;
use seal::tip::{Last, Tip};
use seal::tree::{Proof, Tree};
use seal::wall_root::WallRoot;
use seal::verify::{Chain, Intact, Verdict};

use seal::written::Written;
use sealer::signing::Sealer;
use base::id::{self, Uuid};
use base::leaf::{self, Domain, Field};
use base::refusal::Refusal as UnitRefusal;
use store::stored::{Cell, Kind};
use seal::verify::Finding;
use seal::verify::Observed;
use seal::verify::Report;
use seal::verify::Compared;

// ---- what every check shares ----

/// The call must not refuse, the refusal being the seal's own: a row's leaf is made with whichever refusal its caller names.
fn fine<T>(what: &str, got: Result<T, Refusal>) -> Result<T, Failure> {
    good(what, got)
}

/// The root of a wall with no unit: the wall's root a block holds where the test says nothing of a wall.
fn wall_root() -> Result<[u8; 32], Failure> {
    fine("an empty wall's root", WallRoot::new()).map(|tree| tree.root())
}

/// A good case whose value is not needed: it must not be refused.
fn accepted<T>(what: &str, got: Result<T, Refusal>) -> Result<(), Failure> {
    fine(what, got).map(|_kept| ())
}

fn seq(number: i64) -> Result<i64, Failure> {
    fine("a sequence number", sequence::parse(number))
}

fn counted(number: i64) -> Result<i64, Failure> {
    fine("a count", count::parse(number))
}

/// The leaf of a version of a record unit numbered `number`: distinct numbers give distinct leaves.
fn leaf(number: i64) -> Result<[u8; 32], Failure> {
    Ok(Domain::Record.leaf(&[Field::Int(number)])?)
}

/// A list of leaves as the one non-empty set the seal takes.
fn leafs(list: Vec<[u8; 32]>) -> Result<Leaves, Failure> {
    fine("leaves", Leaves::parse(list))
}

/// The leaves of a set, listed.
fn listed(set: &Leaves) -> Vec<[u8; 32]> {
    set.iter().copied().collect()
}

/// The tree over a list of leaves.
fn built(list: &[[u8; 32]]) -> Result<Tree, Refusal> {
    Tree::build(&Leaves::parse(list.to_vec())?)
}

/// The tables and entries of a stored block, as the store hands them back.
fn pairs(block: &Stored) -> Vec<(Table, Entry)> {
    block.entries().iter().map(|(table, entry)| (table.clone(), entry.clone())).collect()
}

/// The publication of a stored block's head, as the sealer's signature makes it: the head store's raw number and bytes are
/// parsed into a claim, the sealer signs it, and the signature is checked against the sealer's key (the one way to a
/// `Published`).
fn publication_of(block: &Stored) -> Result<Published, Failure> {
    let sealer = Sealer::for_wall(block.wall(), [7_u8; 32]);
    let claim = fine("a head claim", SignedHead::parse(block.wall(), block.sequence(), &block.head(), &[0_u8; 64]))?;
    let signed = fine("a signed head", sealer.sign(claim.head()))?;
    fine("a publication", signed.published(&sealer.key()))
}

/// The chain the verifier found intact, or the failure of the test.
fn intact_of(wall: Uuid, blocks: Vec<Stored>, publication: &Publication) -> Result<Intact, Failure> {
    match fine("the chain alone", Chain::of(wall, blocks).intact(publication))? {
        Verdict::Intact(chain) => Ok(chain),
        Verdict::Tampered(report) => Err(Failure::unequal("an untouched chain", "intact", report.findings())),
    }
}

/// `many` leaves, numbered from `from`.
fn numbered_leaves(from: i64, many: i64) -> Result<Vec<[u8; 32]>, Failure> {
    (0..many).map(|step| leaf(from.checked_add(step).ok_or_else(|| Failure::overflow("a leaf's number"))?)).collect()
}

fn wall() -> Uuid {
    id::issue()
}

/// What commit `commit` wrote: 2 to 4 leaves in `accounts`, and 1 or 2 in `entries`.
fn written(commit: i64) -> Result<Written, Failure> {
    let past = || Failure::overflow("the number of a commit's leaf");
    let base = commit.checked_mul(1000).ok_or_else(past)?;
    let accounts = Written::of(Table::Transactions, leafs(numbered_leaves(base, (commit % 3).checked_add(2).ok_or_else(past)?)?)?);
    let entries = numbered_leaves(base.checked_add(500).ok_or_else(past)?, (commit % 2).checked_add(1).ok_or_else(past)?)?;
    fine("the entries", accounts.and(Table::Triggers, leafs(entries)?))
}

/// The chain of commits 1 to `commits` of one wall, as the writer makes it and the engine would store it, and the leaves
/// the rows of each commit recompute to.
fn chain(wall: Uuid, commits: i64) -> Result<(Vec<Stored>, Vec<Observed<std::convert::Infallible>>), Failure> {
    let mut tip = Tip::new(wall);
    let mut blocks = Vec::new();
    let mut observed = Vec::new();
    for commit in 1..=commits {
        let rows = written(commit)?;
        let (block, next) = fine("a block", tip.seal(&rows, wall_root()?))?;
        tip = next;
        observed.push(fine("an observed commit", Observed::<std::convert::Infallible>::of(seq(commit)?, rows))?);
        blocks.push(block.stored());
    }
    Ok((blocks, observed))
}

fn check(wall: Uuid, blocks: &[Stored], observed: &[Observed<std::convert::Infallible>], published: Option<&Published>) -> Result<Report<std::convert::Infallible>, Failure> {
    let publication = match published {
        None => Publication::Nothing,
        Some(head) => Publication::Latest(head.clone()),
    };
    fine("verifying", Chain::of(wall, blocks.to_vec()).verify(observed, &[], &publication))
}

/// The report's findings must be exactly `expected`, whatever the order.
fn exactly(what: &str, report: &Report<std::convert::Infallible>, mut expected: Vec<Finding<std::convert::Infallible>>) -> Result<(), Failure> {
    let mut found = report.findings().to_vec();
    found.sort();
    expected.sort();
    if found == expected { Ok(()) } else { Err(Failure::unequal("the findings, exactly", &expected, &found).within(what)) }
}

fn block_of(blocks: &[Stored], number: i64) -> Result<&Stored, Failure> {
    let wanted = seq(number)?;
    blocks.iter().find(|block| block.sequence() == wanted).ok_or_else(|| Failure::missing("such block", blocks).within(&number))
}

// ---- correct: the tree, written again from the text of RFC 6962 ----

fn tree_leaf_hash(leaf: [u8; 32]) -> Result<[u8; 32], Failure> {
    Ok(Domain::TreeLeaf.leaf(&[Field::Leaf(leaf)])?)
}

fn tree_node_hash(left: [u8; 32], right: [u8; 32]) -> Result<[u8; 32], Failure> {
    Ok(Domain::TreeNode.leaf(&[Field::Leaf(left), Field::Leaf(right)])?)
}

/// RFC 6962, section 2.1: k is the largest power of two smaller than n.
fn split_point(n: usize) -> Result<usize, Failure> {
    let mut k = 1_usize;
    loop {
        let next = k.checked_mul(2).ok_or_else(|| Failure::overflow("a split point"))?;
        if next < n {
            k = next;
        } else {
            return Ok(k);
        }
    }
}

/// RFC 6962, section 2.1: MTH(D[n]) by its recursive definition.
fn reference_root(leaves: &[[u8; 32]]) -> Result<[u8; 32], Failure> {
    match leaves {
        [] => Err(Failure::missing("leaf", leaves)),
        [one] => tree_leaf_hash(*one),
        [_, _, ..] => {
            let k = split_point(leaves.len())?;
            let (left, right) = leaves.split_at_checked(k).ok_or_else(|| Failure::missing("split point", leaves))?;
            tree_node_hash(reference_root(left)?, reference_root(right)?)
        }
    }
}

/// RFC 6962, section 2.1.1: PATH(m, D[n]) by its recursive definition.
fn reference_path(m: usize, leaves: &[[u8; 32]]) -> Result<Vec<[u8; 32]>, Failure> {
    match leaves {
        [] | [_] => Ok(Vec::new()),
        [_, _, ..] => {
            let k = split_point(leaves.len())?;
            let (left, right) = leaves.split_at_checked(k).ok_or_else(|| Failure::missing("split point", leaves))?;
            if m < k {
                let mut path = reference_path(m, left)?;
                path.push(reference_root(right)?);
                Ok(path)
            } else {
                let rest = m.checked_sub(k).ok_or_else(|| Failure::overflow("a place less its split"))?;
                let mut path = reference_path(rest, right)?;
                path.push(reference_root(left)?);
                Ok(path)
            }
        }
    }
}

fn first(many: usize) -> Result<Vec<[u8; 32]>, Failure> {
    numbered_leaves(0, i64::try_from(many)?)
}

fn root_leaf(root: [u8; 32]) -> [u8; 32] {
    root
}

fn head_leaf(head: [u8; 32]) -> [u8; 32] {
    head
}

#[test]
fn correct_the_roots_of_1_to_9_leaves_have_the_shape_of_rfc_6962() -> Result<(), Failure> {
    for many in 1..=9_usize {
        let ls = first(many)?;
        let tree = fine("a tree", built(&ls))?;
        let reference = reference_root(&ls)?;
        if root_leaf(tree.root()) != reference {
            return Err(Failure::unequal("the root, as the RFC gives it", &reference, &tree.root()).within(&many));
        }
    }
    Ok(())
}

#[test]
fn correct_inclusion_proofs_equal_the_rfc_audit_path_and_verify_for_1_to_40_leaves() -> Result<(), Failure> {
    for many in 1..=40_usize {
        let ls = first(many)?;
        let tree = fine("a tree", built(&ls))?;
        for (index, one) in ls.iter().enumerate() {
            let proof = fine("a proof", tree.proof(index))?;
            let reference = reference_path(index, &ls)?;
            if proof.path() != reference.as_slice() {
                return Err(Failure::unequal("the path, as the RFC gives it", &reference, &proof.path()).within(&(index, many)));
            }
            if proof.index() != index || proof.size() != tree.size() {
                return Err(Failure::unequal("the place and size the proof names", &(index, tree.size()), &(proof.index(), proof.size())).within(&(index, many)));
            }
            fine("a proof verifies", proof.verify(*one, tree.root()))?;
        }
    }
    Ok(())
}

#[test]
fn correct_a_proof_is_refused_for_another_leaf_root_place_size_or_length() -> Result<(), Failure> {
    let ls = first(11)?;
    let tree = fine("a tree", built(&ls))?;
    let proof = fine("a proof", tree.proof(5))?;
    let own = leaf(5)?;
    fine("the good case", proof.verify(own, tree.root()))?;
    want("another leaf", proof.verify(leaf(6)?, tree.root()), &Refusal::ProofDoesNotReachRoot)?;
    let other_root = fine("another tree", built(&first(10)?))?.root();
    want("another root", proof.verify(own, other_root), &Refusal::ProofDoesNotReachRoot)?;
    let path = proof.path().to_vec();
    let mut shorter = path.clone();
    shorter.truncate(path.len().checked_sub(1).ok_or_else(|| Failure::missing("node to cut from the path", &path))?);
    let short = fine("a stored proof", Proof::parse(5, tree.size(), shorter))?;
    want("a path one short", short.verify(own, tree.root()), &Refusal::ProofPathLength)?;
    let mut longer = path.clone();
    longer.push(leaf(77)?);
    let long = fine("a stored proof", Proof::parse(5, tree.size(), longer))?;
    want("a path one long", long.verify(own, tree.root()), &Refusal::ProofPathLength)?;
    let elsewhere = fine("a stored proof", Proof::parse(4, tree.size(), path.clone()))?;
    want("another place", elsewhere.verify(own, tree.root()), &Refusal::ProofDoesNotReachRoot)?;
    let smaller = fine("a stored proof", Proof::parse(5, counted(6)?, path.clone()))?;
    want("a size whose tree needs a shorter path", smaller.verify(own, tree.root()), &Refusal::ProofPathLength)?;
    // The RFC's walk binds the path's shape, not the exact size: a path that fits 12 leaves as well as 11 reaches the same
    // root. That is why a block holds each table's count in its head and `Block::proves` compares it with the proof's size.
    let same_shape = fine("a stored proof", Proof::parse(5, counted(12)?, path))?;
    fine("a size with the same path shape", same_shape.verify(own, tree.root()))
}

#[test]
fn correct_a_proof_place_outside_its_size_is_refused() -> Result<(), Failure> {
    let tree = fine("a tree", built(&first(4)?))?;
    accepted("the last place", tree.proof(3))?;
    want("the place after the last", tree.proof(4), &Refusal::ProofIndexOutOfRange)?;
    accepted("a stored proof at the last place", Proof::parse(3, tree.size(), Vec::new()))?;
    want("a stored proof past the last", Proof::parse(4, tree.size(), Vec::new()), &Refusal::ProofIndexOutOfRange)
}

// ---- correct: the parsers and the writer's chain ----

#[test]
fn correct_a_row_with_no_leaf_of_its_own_has_a_leaf_over_its_table_and_every_cell() -> Result<(), Failure> {
    let cells = vec![Cell::Int(7), Cell::Text(String::from("a")), Cell::Absent(Kind::Leaf)];
    let base = fine("a row leaf", support::row::Celled::of(cells.clone()).leaf_in(Table::TransactionFacts))?;
    let again = fine("a row leaf again", support::row::Celled::of(cells.clone()).leaf_in(Table::TransactionFacts))?;
    if base != again {
        return Err(Failure::unequal("the leaf of the same row, made again", &base, &again));
    }
    if base == fine("another table", support::row::Celled::of(cells.clone()).leaf_in(Table::TriggerFacts))? {
        return Err(Failure::unequal("the leaf of the same cells in another table", "another leaf", &base));
    }
    let other_number = vec![Cell::Int(8), Cell::Text(String::from("a")), Cell::Absent(Kind::Leaf)];
    let other_text = vec![Cell::Int(7), Cell::Text(String::from("b")), Cell::Absent(Kind::Leaf)];
    let present = vec![Cell::Int(7), Cell::Text(String::from("a")), Cell::Leaf(leaf(1)?)];
    let fewer = vec![Cell::Int(7), Cell::Text(String::from("a"))];
    for (what, changed) in [("a number", other_number), ("a text", other_text), ("an absent cell made present", present), ("a cell less", fewer)] {
        if base == fine(what, support::row::Celled::of(changed).leaf_in(Table::TransactionFacts))? {
            return Err(Failure::unequal("the leaf after a cell changed", "another leaf", &base).within(what));
        }
    }
    Ok(())
}

#[test]
fn correct_the_sealed_tables_are_twentyeight_and_stand_in_ascending_order_of_name() -> Result<(), Failure> {
    let names: Vec<&str> = Table::each().map(Table::name).collect();
    let mut ascending = names.clone();
    ascending.sort_unstable();
    if names != ascending {
        return Err(Failure::unequal("the tables in ascending order of name", &ascending, &names));
    }
    // Every table `store::table::tables!` names, the act nodes and the grant nodes among them (design.md section 3 and 4.5),
    // each a table of rows a transaction made. A table added to the schema changes this count and is read here.
    if Table::each().count() != 28 {
        return Err(Failure::unequal("the count of the sealed tables", &28, &Table::each().count()));
    }
    Ok(())
}

#[test]
fn correct_a_sequence_and_a_count_are_1_or_more_and_never_wrap() -> Result<(), Failure> {
    want("sequence 0", sequence::parse(0), &Refusal::SequenceNotPositive)?;
    want("sequence below 0", sequence::parse(-5), &Refusal::SequenceNotPositive)?;
    let top = seq(i64::MAX)?;
    want("the number after the highest", sequence::following(top), &Refusal::SequenceExhausted)?;
    want("the number before the first", sequence::preceding(sequence::FIRST), &Refusal::SequenceNotPositive)?;
    let second = fine("the number after 1", sequence::following(sequence::FIRST))?;
    if second != 2 {
        return Err(Failure::unequal("the number after 1", &2, &second));
    }
    want("count 0", count::parse(0), &Refusal::CountNotPositive)?;
    want("a count of no length", count::of_len(0), &Refusal::CountNotPositive)?;
    let three = fine("a count of 3", count::of_len(3))?;
    if three == 3 { Ok(()) } else { Err(Failure::unequal("the count of a length of 3", &3, &three)) }
}

#[test]
fn correct_a_commit_names_each_table_once_and_gives_each_leaves() -> Result<(), Failure> {
    want("a table with no leaf", Leaves::parse(Vec::new()), &Refusal::TableWithoutLeaves)?;
    let one = Written::of(Table::Transactions, leafs(numbered_leaves(0, 2)?)?);
    want("a table named twice", one.clone().and(Table::Transactions, leafs(numbered_leaves(5, 1)?)?), &Refusal::TableRepeated)?;
    let two = fine("two tables", one.and(Table::Triggers, leafs(numbered_leaves(5, 1)?)?))?;
    if two.tables().len() == 2 { Ok(()) } else { Err(Failure::unequal("the tables held", &2, &two.tables().len())) }
}

#[test]
fn correct_a_listed_table_with_no_leaf_is_absent_and_with_a_leaf_is_held_once() -> Result<(), Failure> {
    let one = Written::of(Table::Transactions, leafs(numbered_leaves(0, 2)?)?);
    let none = fine("an empty list adds nothing", one.clone().listed(Table::Triggers, Vec::new()))?;
    if none != one {
        return Err(Failure::unequal("a commit after a table with no leaf is listed", &one, &none));
    }
    let with = fine("a list with leaves", one.clone().listed(Table::Triggers, numbered_leaves(5, 1)?))?;
    if with.leaves_of(&Table::Triggers).map(Leaves::length) != Some(Ok(1)) || with.tables().len() != 2 {
        return Err(Failure::unequal("a commit with a listed table of one leaf", "two tables, the listed one with one leaf", &with));
    }
    want("a listed table named twice", one.listed(Table::Transactions, numbered_leaves(5, 1)?), &Refusal::TableRepeated)
}

#[test]
fn correct_the_chain_numbers_from_1_with_no_gap_and_each_block_carries_the_head_before() -> Result<(), Failure> {
    let (blocks, _observed) = chain(wall(), 6)?;
    let mut before: Option<[u8; 32]> = None;
    for (expected, block) in (1_i64..).zip(&blocks) {
        if block.sequence() != seq(expected)? {
            return Err(Failure::unequal("the block's number", &expected, &block.sequence()));
        }
        let previous = match before {
            None => Previous::First,
            Some(head) => Previous::After(head),
        };
        if block.previous() != previous {
            return Err(Failure::unequal("the head before the block", &previous, &block.previous()).within(&expected));
        }
        let recomputed = fine("recomputing", block.recomputed())?;
        if recomputed != block.head() {
            return Err(Failure::unequal("the block's head, recomputed from its fields", &recomputed, &block.head()).within(&expected));
        }
        before = Some(block.head());
    }
    Ok(())
}

#[test]
fn correct_the_head_is_the_one_formula_over_the_fields_in_their_fixed_order() -> Result<(), Failure> {
    let w = wall();
    let (blocks, _observed) = chain(w, 2)?;
    let mut before: Option<[u8; 32]> = None;
    for block in &blocks {
        let mut fields = vec![
            Field::Id(w),
            Field::Int(block.sequence()),
            match before {
                None => Field::Absent,
                Some(head) => Field::Leaf(head_leaf(head)),
            },
            // The wall root of the commit follows the previous head (design.md 4.6, section 6 step 9).
            Field::Leaf(root_leaf(block.wall_root())),
            Field::Int(i64::try_from(block.entries().len())?),
        ];
        for (table, entry) in block.entries() {
            fields.push(Field::Text(table.clone().name().into()));
            fields.push(Field::Int(entry.count()));
            fields.push(Field::Leaf(root_leaf(entry.root())));
        }
        let expected = Domain::Block.leaf(&fields)?;
        if head_leaf(block.head()) != expected {
            return Err(Failure::unequal("the head, by the one formula over its fields", &expected, &block.head()).within(&block.sequence()));
        }
        before = Some(block.head());
    }
    Ok(())
}

#[test]
fn correct_each_block_holds_one_root_per_table_it_wrote_and_none_for_one_it_did_not() -> Result<(), Failure> {
    let w = wall();
    let only_accounts = Written::of(Table::Transactions, leafs(numbered_leaves(0, 3)?)?);
    let (block, _tip) = fine("a block", Tip::new(w).seal(&only_accounts, wall_root()?))?;
    if block.entries().len() != 1 || block.entry(&Table::Triggers).is_some() {
        return Err(Failure::unequal("the tables of a block whose commit wrote one", &Table::Transactions, block.entries()));
    }
    let entry = block.entry(&Table::Transactions).ok_or_else(|| Failure::missing("entry of the written table", block.entries()))?;
    let tree = fine("a tree", built(&numbered_leaves(0, 3)?))?;
    if entry.count() != counted(3)? || entry.root() != tree.root() {
        return Err(Failure::unequal("the count and Merkle root of the leaves written", &(3, tree.root()), &(entry.count(), entry.root())));
    }
    Ok(())
}

#[test]
fn correct_a_stored_block_holds_its_tables_once_and_the_order_is_held_by_the_type() -> Result<(), Failure> {
    let w = wall();
    let (blocks, _observed) = chain(w, 1)?;
    let block = block_of(&blocks, 1)?;
    let entries = pairs(block);
    accepted("the good case", Stored::parse(w, block.sequence(), block.previous(), block.wall_root(), entries.clone(), block.head()))?;
    want("no table", Stored::parse(w, block.sequence(), block.previous(), block.wall_root(), Vec::new(), block.head()), &Refusal::BlockWithoutEntries)?;
    let mut swapped = entries.clone();
    swapped.reverse();
    let reordered = fine("tables swapped", Stored::parse(w, block.sequence(), block.previous(), block.wall_root(), swapped, block.head()))?;
    if &reordered != block {
        return Err(Failure::unequal("the block, its tables handed in another order", block, &reordered));
    }
    let twice: Vec<(Table, Entry)> = entries.iter().chain(entries.iter()).cloned().collect();
    want("a table twice", Stored::parse(w, block.sequence(), block.previous(), block.wall_root(), twice, block.head()), &Refusal::TableRepeated)
}

#[test]
fn correct_an_earlier_version_is_proven_by_its_inclusion_in_its_block_of_the_published_chain() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let last = block_of(&blocks, 8)?;
    let published = publication_of(last)?;
    let report = check(w, &blocks, &observed, Some(&published))?;
    exactly("the chain the proof rests on", &report, Vec::new())?;
    let intact = intact_of(w, blocks.clone(), &Publication::Latest(published))?;
    let verified = |number: i64| intact.block(seq(number)?).ok_or_else(|| Failure::missing("such verified block", &intact.blocks()).within(&number));
    let rows = written(3)?;
    let accounts = Table::Transactions;
    let ls = rows.leaves_of(&accounts).ok_or_else(|| Failure::missing("leaves of the accounts", &rows))?;
    let tree = fine("a tree", Tree::build(ls))?;
    let version = ls.get(1).copied().ok_or_else(|| Failure::missing("second leaf", ls))?;
    let proof = fine("a proof", tree.proof(1))?;
    let block = verified(3)?;
    fine("the good case", block.proves(&accounts, version, &proof))?;
    want("another version", block.proves(&accounts, leaf(31)?, &proof), &Refusal::ProofDoesNotReachRoot)?;
    want("a table the commit did not write", block.proves(&Table::UnitVersions, version, &proof), &Refusal::ProofTableNotInBlock)?;
    let other = fine("a proof of another size", built(&numbered_leaves(0, 9)?))?;
    let other_proof = fine("a proof", other.proof(1))?;
    want("a proof of another size", block.proves(&accounts, version, &other_proof), &Refusal::ProofSizeNotTheBlocks)?;
    let earlier = verified(2)?;
    want("the commit's block, not another's", earlier.proves(&accounts, version, &proof), &Refusal::ProofSizeNotTheBlocks)
}

#[test]
fn correct_every_refusal_has_its_own_code_and_the_units_passes_up_with_its() -> Result<(), Failure> {
    let own = ban::table(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/refusal.rs"),
        "Refusal",
        |code| {
            let number = base::code_number(code).map_err(|malformed| Failure::unequal("a code", "a well-formed code", &malformed))?;
            Ok(Refusal::from_number(number)?)
        },
        Refusal::code,
    )?;
    let mut codes: Vec<&str> = own.iter().map(Refusal::code).collect();
    codes.sort_unstable();
    codes.dedup();
    if codes.len() != own.len() {
        return Err(Failure::unequal("the distinct codes of the refusals", &own.len(), &codes.len()));
    }
    if codes.iter().any(|code| !code.starts_with("JG7")) {
        return Err(Failure::unequal("the codes of the seal", "JG700 to JG799", &codes));
    }
    let passed = Refusal::from(UnitRefusal::LeafNotThirtyTwoBytes);
    if passed.code() != UnitRefusal::LeafNotThirtyTwoBytes.code() {
        return Err(Failure::unequal("the code of the unit's refusal passed up", UnitRefusal::LeafNotThirtyTwoBytes.code(), passed.code()));
    }
    want("a root of 31 bytes", leaf::parse(&[0_u8; 31]).map_err(Refusal::from), &passed)?;
    want("a head of 33 bytes", leaf::parse(&[0_u8; 33]).map_err(Refusal::from), &passed)
}

// ---- deterministic ----

fn heads(blocks: &[Stored]) -> Vec<[u8; 32]> {
    blocks.iter().map(Stored::head).collect()
}

/// Commits 1 to 4 where the commit numbered `at` wrote `rows` instead of its own.
fn chain_with(w: Uuid, at: i64, rows: &Written) -> Result<Vec<Stored>, Failure> {
    let mut tip = Tip::new(w);
    let mut blocks = Vec::new();
    for commit in 1..=4_i64 {
        let own = if commit == at { rows.clone() } else { written(commit)? };
        let (block, next) = fine("a block", tip.seal(&own, wall_root()?))?;
        tip = next;
        blocks.push(block.stored());
    }
    Ok(blocks)
}

fn last_head(blocks: &[Stored]) -> Result<[u8; 32], Failure> {
    blocks.last().map(Stored::head).ok_or_else(|| Failure::missing("last block", blocks))
}

#[test]
fn deterministic_a_changed_leaf_changes_its_head_and_every_head_after_and_none_before() -> Result<(), Failure> {
    let w = wall();
    let base = heads(&chain_with(w, 0, &written(1)?)?);
    let mut accounts = numbered_leaves(3000, 2)?;
    accounts.push(leaf(424_242)?);
    let changed = Written::of(Table::Transactions, leafs(accounts)?);
    let other = heads(&chain_with(w, 3, &changed)?);
    for (number, (before, after)) in (1_usize..).zip(base.iter().zip(&other)) {
        let later = number >= 3;
        if later == (before == after) {
            return Err(Failure::unequal("whether the head moved when commit 3 changed", &later, &(before != after)).within(&number));
        }
    }
    Ok(())
}

#[test]
fn deterministic_the_order_of_leaves_the_table_the_wall_and_the_commits_order_each_change_the_head() -> Result<(), Failure> {
    let w = wall();
    let base_last = last_head(&chain_with(w, 0, &written(1)?)?)?;

    let mut reordered = numbered_leaves(2000, 4)?;
    reordered.swap(0, 1);
    let swapped = Written::of(Table::Transactions, leafs(reordered)?);
    let swapped = fine("leaves swapped", swapped.and(Table::Triggers, leafs(numbered_leaves(2500, 1)?)?))?;
    if last_head(&chain_with(w, 2, &swapped)?)? == base_last {
        return Err(Failure::unequal("the last head after two leaves were swapped", "another head", &base_last));
    }

    let moved = Written::of(Table::UnitVersions, leafs(numbered_leaves(2000, 4)?)?);
    let moved = fine("another table", moved.and(Table::Triggers, leafs(numbered_leaves(2500, 1)?)?))?;
    if last_head(&chain_with(w, 2, &moved)?)? == base_last {
        return Err(Failure::unequal("the last head of the same leaves in another table", "another head", &base_last));
    }

    if last_head(&chain_with(wall(), 0, &written(1)?)?)? == base_last {
        return Err(Failure::unequal("the last head of another wall", "another head", &base_last));
    }

    let mut tip = Tip::new(w);
    let mut tail = None;
    for commit in [2_i64, 1, 3, 4] {
        let (block, next) = fine("a block", tip.seal(&written(commit)?, wall_root()?))?;
        tip = next;
        tail = Some(block.head());
    }
    if tail == Some(base_last) { Err(Failure::unequal("the last head after commits 1 and 2 were swapped", "another head", &tail)) } else { Ok(()) }
}

#[test]
fn deterministic_the_order_a_commit_names_its_tables_in_changes_nothing() -> Result<(), Failure> {
    let w = wall();
    let one = Written::of(Table::Transactions, leafs(numbered_leaves(0, 2)?)?);
    let one = fine("accounts first", one.and(Table::Triggers, leafs(numbered_leaves(9, 3)?)?))?;
    let two = Written::of(Table::Triggers, leafs(numbered_leaves(9, 3)?)?);
    let two = fine("entries first", two.and(Table::Transactions, leafs(numbered_leaves(0, 2)?)?))?;
    let (a, _tip) = fine("a block", Tip::new(w).seal(&one, wall_root()?))?;
    let (b, _tip) = fine("a block", Tip::new(w).seal(&two, wall_root()?))?;
    if a == b { Ok(()) } else { Err(Failure::unequal("the block, its tables named in another order", &a, &b)) }
}

// ---- immutable and audited: each tampering named exactly ----

fn rows_without(observed: Vec<Observed<std::convert::Infallible>>, commit: i64) -> Vec<Observed<std::convert::Infallible>> {
    observed.into_iter().filter(|rows| rows.commit() != commit).collect()
}

fn rows_replaced(observed: Vec<Observed<std::convert::Infallible>>, commit: i64, with: &Written) -> Result<Vec<Observed<std::convert::Infallible>>, Failure> {
    observed
        .into_iter()
        .map(|rows| if rows.commit() == commit { fine("an observed commit", Observed::<std::convert::Infallible>::of(commit, with.clone())) } else { Ok(rows) })
        .collect()
}

fn blocks_replaced(blocks: Vec<Stored>, with: &Stored) -> Vec<Stored> {
    blocks.into_iter().map(|block| if block.sequence() == with.sequence() { with.clone() } else { block }).collect()
}

/// `written(commit)` with `accounts` and `entries` each changed by the closure given for it.
fn written_with(
    commit: i64,
    accounts: impl Fn(Vec<[u8; 32]>) -> Result<Vec<[u8; 32]>, Failure>,
    entries: impl Fn(Vec<[u8; 32]>) -> Result<Vec<[u8; 32]>, Failure>,
) -> Result<Written, Failure> {
    let original = written(commit)?;
    let in_accounts = accounts(original.leaves_of(&Table::Transactions).map(listed).ok_or_else(|| Failure::missing("leaves of the accounts", &original))?)?;
    let in_entries = entries(original.leaves_of(&Table::Triggers).map(listed).ok_or_else(|| Failure::missing("leaves of the entries", &original))?)?;
    let rows = Written::of(Table::Transactions, leafs(in_accounts)?);
    fine("the tampered rows", rows.and(Table::Triggers, leafs(in_entries)?))
}

/// The same block with its tables replaced and the head it held, which no longer fits its fields.
fn block_with_stale_head(block: &Stored, entries: Vec<(Table, Entry)>) -> Result<Stored, Failure> {
    fine("a stored block", Stored::parse(block.wall(), block.sequence(), block.previous(), block.wall_root(), entries, block.head()))
}

/// The same block with its tables and previous head replaced and its head recomputed, as a superuser who recomputes
/// would store it.
fn block_with_new_head(block: &Stored, previous: Previous, entries: Vec<(Table, Entry)>) -> Result<Stored, Failure> {
    let stale = fine("a stored block", Stored::parse(block.wall(), block.sequence(), previous.clone(), block.wall_root(), entries.clone(), block.head()))?;
    let head = fine("recomputing", stale.recomputed())?;
    fine("a stored block", Stored::parse(block.wall(), block.sequence(), previous, block.wall_root(), entries, head))
}

fn first_root_replaced(block: &Stored) -> Result<Vec<(Table, Entry)>, Failure> {
    let forged = fine("a root", leaf::parse(&[7_u8; 32]).map_err(Refusal::from))?;
    let mut entries = pairs(block);
    let (_table, first_entry) = entries.first_mut().ok_or_else(|| Failure::missing("table", block))?;
    *first_entry = fine("an entry", Entry::of(first_entry.count(), forged))?;
    Ok(entries)
}

/// The blocks after a removal, relinked and their heads recomputed one after another.
fn relinked(after: &[Stored], from: [u8; 32]) -> Result<Vec<Stored>, Failure> {
    let mut previous = from;
    let mut made = Vec::new();
    for block in after {
        let next = block_with_new_head(block, Previous::After(previous), pairs(block))?;
        previous = next.head();
        made.push(next);
    }
    Ok(made)
}

fn without(blocks: &[Stored], numbers: &[i64]) -> Vec<Stored> {
    blocks.iter().filter(|block| !numbers.contains(&block.sequence())).cloned().collect()
}

fn upto(blocks: &[Stored], number: i64) -> Vec<Stored> {
    blocks.iter().filter(|block| block.sequence() <= number).cloned().collect()
}

fn from_number(blocks: &[Stored], number: i64) -> Vec<Stored> {
    blocks.iter().filter(|block| block.sequence() >= number).cloned().collect()
}

fn found(commit: i64, table: Table, make: fn(i64, Table) -> Finding<std::convert::Infallible>) -> Result<Finding<std::convert::Infallible>, Failure> {
    Ok(make(seq(commit)?, table))
}

fn changed(commit: i64, table: Table) -> Result<Finding<std::convert::Infallible>, Failure> {
    found(commit, table, |commit, table| Finding::<std::convert::Infallible>::RowChanged { commit, table })
}

fn removed(commit: i64, table: Table) -> Result<Finding<std::convert::Infallible>, Failure> {
    found(commit, table, |commit, table| Finding::<std::convert::Infallible>::RowRemoved { commit, table })
}

fn added(commit: i64, table: Table) -> Result<Finding<std::convert::Infallible>, Failure> {
    found(commit, table, |commit, table| Finding::<std::convert::Infallible>::RowAdded { commit, table })
}

fn first_leaf_replaced(mut leaves: Vec<[u8; 32]>) -> Result<Vec<[u8; 32]>, Failure> {
    let first_leaf = leaves.first_mut().ok_or_else(|| Failure::missing("first leaf", "no leaves"))?;
    *first_leaf = leaf(999_999)?;
    Ok(leaves)
}

#[test]
fn immutable_an_untouched_record_is_intact_and_the_report_says_what_it_checked() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let published = publication_of(block_of(&blocks, 8)?)?;
    let report = check(w, &blocks, &observed, Some(&published))?;
    exactly("an untouched record", &report, Vec::new())?;
    if report.blocks() == 8 && report.commits() == Compared::Commits(8) && report.findings().is_empty() {
        Ok(())
    } else {
        Err(Failure::unequal("the blocks and commits the report checked", &(8, Compared::Commits(8)), &(report.blocks(), report.commits())))
    }
}

#[test]
fn immutable_a_changed_row_is_named_by_its_commit_and_table() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let in_accounts = written_with(4, first_leaf_replaced, Ok)?;
    let report = check(w, &blocks, &rows_replaced(observed.clone(), seq(4)?, &in_accounts)?, None)?;
    exactly("a row of the accounts of commit 4 changed", &report, vec![changed(4, Table::Transactions)?])?;
    let in_entries = written_with(4, Ok, first_leaf_replaced)?;
    let report = check(w, &blocks, &rows_replaced(observed.clone(), seq(4)?, &in_entries)?, None)?;
    exactly("a row of the entries of commit 4 changed", &report, vec![changed(4, Table::Triggers)?])?;
    let in_both = written_with(4, first_leaf_replaced, first_leaf_replaced)?;
    let report = check(w, &blocks, &rows_replaced(observed, seq(4)?, &in_both)?, None)?;
    exactly("a row of each table of commit 4 changed", &report, vec![changed(4, Table::Transactions)?, changed(4, Table::Triggers)?])
}

#[test]
fn immutable_a_removed_row_or_a_removed_commit_of_rows_is_named() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let one_entry_less = written_with(
        5,
        Ok,
        |mut entries| {
            let gone = entries.pop();
            if gone.is_some() { Ok(entries) } else { Err(Failure::missing("entry to remove", &entries)) }
        },
    )?;
    let report = check(w, &blocks, &rows_replaced(observed.clone(), seq(5)?, &one_entry_less)?, None)?;
    exactly("a row of the entries of commit 5 removed", &report, vec![removed(5, Table::Triggers)?])?;
    let report = check(w, &blocks, &rows_without(observed, seq(6)?), None)?;
    exactly("every row of commit 6 removed", &report, vec![removed(6, Table::Transactions)?, removed(6, Table::Triggers)?])
}

#[test]
fn immutable_an_added_row_or_an_added_table_is_named() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let one_more = written_with(
        3,
        |mut accounts| {
            accounts.push(leaf(888_888)?);
            Ok(accounts)
        },
        Ok,
    )?;
    let report = check(w, &blocks, &rows_replaced(observed.clone(), seq(3)?, &one_more)?, None)?;
    exactly("a row added to the accounts of commit 3", &report, vec![added(3, Table::Transactions)?])?;
    let elsewhere = fine("a table the commit did not write", written(3)?.and(Table::UnitVersions, leafs(vec![leaf(1)?])?))?;
    let report = check(w, &blocks, &rows_replaced(observed, seq(3)?, &elsewhere)?, None)?;
    exactly("a row in a table commit 3 did not write", &report, vec![added(3, Table::UnitVersions)?])
}

#[test]
fn immutable_a_changed_block_is_named_whether_or_not_its_head_was_recomputed() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let four = block_of(&blocks, 4)?;
    let stale = block_with_stale_head(four, first_root_replaced(four)?)?;
    let report = check(w, &blocks_replaced(blocks.clone(), &stale), &observed, None)?;
    exactly("block 4 changed, its head left as it was", &report, vec![Finding::<std::convert::Infallible>::BlockChanged { sequence: seq(4)? }])?;
    let fresh = block_with_new_head(four, four.previous(), first_root_replaced(four)?)?;
    let report = check(w, &blocks_replaced(blocks.clone(), &fresh), &observed, None)?;
    exactly("block 4 changed and its head recomputed", &report, vec![Finding::<std::convert::Infallible>::BlockChanged { sequence: seq(4)? }])?;
    let first = block_of(&blocks, 1)?;
    let linked_to_nothing = block_with_new_head(first, Previous::After(four.head()), pairs(first))?;
    let report = check(w, &blocks_replaced(blocks.clone(), &linked_to_nothing), &observed, None)?;
    exactly("the first block made to follow another", &report, vec![Finding::<std::convert::Infallible>::BlockChanged { sequence: seq(1)? }])?;
    let five = block_of(&blocks, 5)?;
    let of_another_wall = fine("a stored block", Stored::parse(wall(), five.sequence(), five.previous(), five.wall_root(), pairs(five), five.head()))?;
    let report = check(w, &blocks_replaced(blocks, &of_another_wall), &observed, None)?;
    exactly("block 5 of another wall", &report, vec![Finding::<std::convert::Infallible>::BlockChanged { sequence: seq(5)? }])
}

#[test]
fn immutable_a_duplicated_block_is_named_by_its_number() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 6)?;
    let three = block_of(&blocks, 3)?.clone();
    let mut doubled = upto(&blocks, 3);
    doubled.push(three);
    doubled.extend(from_number(&blocks, 4));
    let report = check(w, &doubled, &observed, None)?;
    exactly("block 3 twice", &report, vec![Finding::<std::convert::Infallible>::BlockChanged { sequence: seq(3)? }])
}

#[test]
fn immutable_a_removed_block_is_named_by_its_number() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let report = check(w, &without(&blocks, &[4]), &observed, None)?;
    exactly("block 4 removed", &report, vec![Finding::<std::convert::Infallible>::BlockRemoved { from: seq(4)?, to: seq(4)? }])?;
    let report = check(w, &without(&blocks, &[3, 4]), &observed, None)?;
    exactly("blocks 3 and 4 removed", &report, vec![Finding::<std::convert::Infallible>::BlockRemoved { from: seq(3)?, to: seq(4)? }])?;
    let report = check(w, &without(&blocks, &[1]), &observed, None)?;
    exactly("the first block removed", &report, vec![Finding::<std::convert::Infallible>::BlockRemoved { from: seq(1)?, to: seq(1)? }])
}

#[test]
fn immutable_a_gap_in_the_numbers_is_named_when_the_blocks_after_it_were_relinked() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let three = block_of(&blocks, 3)?.head();
    let mut stored = upto(&blocks, 3);
    stored.extend(relinked(&from_number(&blocks, 5), three)?);
    let report = check(w, &stored, &observed, None)?;
    exactly("block 4 removed and every block after it recomputed", &report, vec![Finding::<std::convert::Infallible>::SequenceGap { from: seq(4)?, to: seq(4)? }])?;
    let chain_only = fine("the chain alone", Chain::of(w, stored.clone()).verify_chain(&Publication::Nothing))?;
    exactly("the chain alone", &chain_only, vec![Finding::<std::convert::Infallible>::SequenceGap { from: seq(4)?, to: seq(4)? }])?;
    if chain_only.blocks() != 7 || chain_only.commits() != Compared::ChainOnly {
        return Err(Failure::unequal("the blocks and commits the chain alone checked", &(7, Compared::ChainOnly), &(chain_only.blocks(), chain_only.commits())));
    }
    let published = publication_of(block_of(&blocks, 8)?)?;
    let report = check(w, &stored, &observed, Some(&published))?;
    exactly(
        "the same, with the head published for block 8 before the recompute",
        &report,
        vec![Finding::<std::convert::Infallible>::SequenceGap { from: seq(4)?, to: seq(4)? }, Finding::<std::convert::Infallible>::BlockChanged { sequence: seq(8)? }],
    )
}

#[test]
fn immutable_a_removed_tail_is_named_by_the_published_head_it_does_not_reach() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let published = publication_of(block_of(&blocks, 8)?)?;
    let tail = Finding::<std::convert::Infallible>::TailRemoved { from: seq(7)?, to: seq(8)? };
    let report = check(w, &upto(&blocks, 6), &observed, Some(&published))?;
    exactly("blocks 7 and 8 removed, their rows left", &report, vec![tail.clone()])?;
    let rows_too = rows_without(rows_without(observed.clone(), seq(7)?), seq(8)?);
    let report = check(w, &upto(&blocks, 6), &rows_too, Some(&published))?;
    exactly("blocks 7 and 8 removed with their rows", &report, vec![tail])?;
    let report = check(w, &[], &[], Some(&published))?;
    exactly("every block removed", &report, vec![Finding::<std::convert::Infallible>::TailRemoved { from: seq(1)?, to: seq(8)? }])
}

#[test]
fn immutable_a_tail_removed_after_the_last_publish_is_not_reachable_but_its_rows_are_named() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let published = publication_of(block_of(&blocks, 6)?)?;
    let report = check(w, &upto(&blocks, 6), &observed, Some(&published))?;
    exactly(
        "blocks 7 and 8 removed after block 6 was published, their rows left",
        &report,
        vec![Finding::<std::convert::Infallible>::CommitNotSealed { commit: seq(7)? }, Finding::<std::convert::Infallible>::CommitNotSealed { commit: seq(8)? }],
    )?;
    let rows_too = rows_without(rows_without(observed, seq(7)?), seq(8)?);
    let report = check(w, &upto(&blocks, 6), &rows_too, Some(&published))?;
    exactly("the same with their rows removed too: the limit of a head published only at block 6", &report, Vec::new())
}

#[test]
fn immutable_the_published_head_names_a_last_block_rewritten_and_recomputed() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let eight = block_of(&blocks, 8)?;
    let published = publication_of(eight)?;
    let rewritten = block_with_new_head(eight, eight.previous(), first_root_replaced(eight)?)?;
    let stored = blocks_replaced(blocks, &rewritten);
    let report = check(w, &stored, &observed, Some(&published))?;
    exactly("block 8 rewritten and recomputed, its head published before", &report, vec![Finding::<std::convert::Infallible>::BlockChanged { sequence: seq(8)? }])?;
    let report = check(w, &stored, &observed, None)?;
    exactly("the same with nothing published: only the rows disagree with it", &report, vec![changed(8, Table::Transactions)?])
}

#[test]
fn immutable_a_commit_with_rows_and_no_block_is_named_not_sealed() -> Result<(), Failure> {
    let w = wall();
    let (blocks, mut observed) = chain(w, 8)?;
    observed.push(fine("an observed commit", Observed::<std::convert::Infallible>::of(seq(9)?, written(9)?))?);
    let report = check(w, &blocks, &observed, None)?;
    exactly("rows of commit 9 with no block", &report, vec![Finding::<std::convert::Infallible>::CommitNotSealed { commit: seq(9)? }])
}

#[test]
fn immutable_what_verifying_is_given_wrong_is_refused_not_guessed() -> Result<(), Failure> {
    let w = wall();
    let (blocks, mut observed) = chain(w, 3)?;
    let published = publication_of(block_of(&blocks, 3)?)?;
    let latest = Publication::Latest(published);
    want("a publication of another wall", Chain::of(wall(), blocks.clone()).verify(&observed, &[], &latest), &Refusal::OfAnotherWall)?;
    want("the chain alone, a publication of another wall", Chain::of(wall(), blocks.clone()).verify_chain(&latest), &Refusal::OfAnotherWall)?;
    observed.push(fine("an observed commit", Observed::<std::convert::Infallible>::of(seq(2)?, written(2)?))?);
    want("commit 2 observed twice", Chain::of(w, blocks).verify(&observed, &[], &Publication::Nothing), &Refusal::ObservedCommitRepeated)
}

#[test]
fn audited_every_tampering_at_once_names_each_attacked_commit_and_no_other() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let published = publication_of(block_of(&blocks, 8)?)?;
    let two_changed = written_with(2, first_leaf_replaced, Ok)?;
    let seven = block_of(&blocks, 7)?;
    let seven_changed = block_with_stale_head(seven, first_root_replaced(seven)?)?;
    let stored = blocks_replaced(without(&blocks, &[5]), &seven_changed);
    let report = check(w, &stored, &rows_replaced(observed, seq(2)?, &two_changed)?, Some(&published))?;
    exactly(
        "a row of commit 2 changed, block 5 removed, block 7 changed",
        &report,
        vec![changed(2, Table::Transactions)?, Finding::<std::convert::Infallible>::BlockRemoved { from: seq(5)?, to: seq(5)? }, Finding::<std::convert::Infallible>::BlockChanged { sequence: seq(7)? }],
    )?;
    let at: Vec<seal::verify::At> = report.findings().iter().map(Finding::at).collect();
    if at == [seal::verify::At::Commit(2), seal::verify::At::Commit(5), seal::verify::At::Commit(7)] { Ok(()) } else { Err(Failure::unequal("the commits the findings start at", &[2, 5, 7], &at)) }
}

#[test]
fn audited_a_recomputed_suffix_is_named_by_the_rows_and_the_published_head() -> Result<(), Failure> {
    let w = wall();
    let (blocks, observed) = chain(w, 8)?;
    let published = publication_of(block_of(&blocks, 8)?)?;
    let four = block_of(&blocks, 4)?;
    let forged = block_with_new_head(four, four.previous(), first_root_replaced(four)?)?;
    let mut stored = upto(&blocks, 3);
    stored.extend(relinked(&[forged], block_of(&blocks, 3)?.head())?);
    let after = stored.last().map(Stored::head).ok_or_else(|| Failure::missing("block 4", &stored))?;
    stored.extend(relinked(&from_number(&blocks, 5), after)?);
    let report = check(w, &stored, &observed, Some(&published))?;
    exactly(
        "block 4 forged and every block after it recomputed, head 8 published before",
        &report,
        vec![changed(4, Table::Transactions)?, Finding::<std::convert::Infallible>::BlockChanged { sequence: seq(8)? }],
    )
}

// ---- a verified chain is its own type ----

#[test]
fn correct_only_a_chain_found_intact_gives_the_blocks_a_writer_resumes_from() -> Result<(), Failure> {
    let w = wall();
    let (blocks, _observed) = chain(w, 4)?;
    let intact = intact_of(w, blocks.clone(), &Publication::Nothing)?;
    if intact.blocks().len() != 4 || intact.wall() != w {
        return Err(Failure::unequal("the count of blocks and the wall of the intact chain", &(4, w), &(intact.blocks().len(), intact.wall())));
    }
    let resumed = Tip::after(&intact);
    let fourth = Last::Sealed { sequence: seq(4)?, head: last_head(&blocks)? };
    if resumed.last() != fourth {
        return Err(Failure::unequal("the end of the tip resumed from the intact chain", &fourth, &resumed.last()));
    }
    let nothing = intact_of(w, Vec::new(), &Publication::Nothing)?;
    if Tip::after(&nothing) != Tip::new(w) {
        return Err(Failure::unequal("the tip after an intact chain of no block", &Tip::new(w), &Tip::after(&nothing)));
    }
    let broken = without(&blocks, &[2]);
    match fine("the chain alone", Chain::of(w, broken).intact(&Publication::Nothing))? {
        Verdict::Tampered(report) => exactly("block 2 removed", &report, vec![Finding::<std::convert::Infallible>::BlockRemoved { from: seq(2)?, to: seq(2)? }]),
        Verdict::Intact(_chain) => Err(Failure::unequal("a chain with a block removed", "tampered", "intact")),
    }
}
