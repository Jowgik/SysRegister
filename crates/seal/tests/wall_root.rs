//! The wall's root over its loose units (design.md 4.6; founder-rulings.md#hash-and-seal, 2026-11-13): the root is the Merkle
//! root over the current hashes of the wall's units, kept in memory, its changed path computed once per batch. Bars: correct
//! (the root follows the units' hashes, each refusal beside its good case), deterministic (the same units and hashes give
//! the same root in any order or batching), immutable (a changed hash changes the root, and a path proves a hash to it).
//! Each check returns `Result<(), Failure>`; no assert macro (clippy.toml).

use base::id::{self, Uuid};
use support::failure::Failure;
use support::row::{good as fine, want};
use base::leaf::{Domain, Field};
use seal::refusal::Refusal;
use seal::wall_root::{Batch, Changed, WallRoot};
use std::collections::BTreeSet;

/// The hash a unit holds at version `version`: distinct for distinct numbers.
fn hash(version: i64) -> Result<[u8; 32], Failure> {
    Ok(Domain::Record.leaf(&[Field::Int(version)])?)
}

fn tree() -> Result<WallRoot, Failure> {
    fine("a tree", WallRoot::new())
}

/// A batch of the given units, each with the hash of the version given.
fn batch(units: &[(Uuid, i64)]) -> Result<Batch, Failure> {
    let mut all = units.iter();
    let Some((unit, version)) = all.next() else {
        return Err(Failure::missing("unit", units));
    };
    let mut made = Batch::of(Changed::new(*unit, hash(*version)?));
    for (unit, version) in all {
        made = fine("a batch", made.and(Changed::new(*unit, hash(*version)?)))?;
    }
    Ok(made)
}

fn apply(tree: &mut WallRoot, units: &[(Uuid, i64)]) -> Result<[u8; 32], Failure> {
    Ok(fine("applying a batch", tree.apply(&batch(units)?))?.root())
}

/// `N` new unit ids.
fn units<const N: usize>() -> [Uuid; N] {
    std::array::from_fn(|_one| id::issue())
}

#[test]
fn deterministic_the_same_units_give_the_same_root_in_any_order_and_batching() -> Result<(), Failure> {
    let all: Vec<(Uuid, i64)> = units::<5>().into_iter().zip(1..).collect();
    let mut one = tree()?;
    let whole = apply(&mut one, &all)?;
    let mut reversed = tree()?;
    let mut last = whole;
    for pair in all.iter().rev() {
        last = apply(&mut reversed, &[*pair])?;
    }
    let mut halves = tree()?;
    let _front = apply(&mut halves, all.get(..2).ok_or_else(|| Failure::missing("first two units", &all))?)?;
    let back = apply(&mut halves, all.get(2..).ok_or_else(|| Failure::missing("last three units", &all))?)?;
    if last != whole || back != whole {
        return Err(Failure::unequal("the root of the same five units reversed, and in two batches", &whole, &(last, back)));
    }
    Ok(())
}

#[test]
fn deterministic_a_tree_changed_in_place_has_the_root_of_one_built_whole() -> Result<(), Failure> {
    let [a, b, c, d] = units();
    let mut changed = tree()?;
    let _built = apply(&mut changed, &[(a, 1), (b, 1), (c, 1), (d, 1)])?;
    let after = apply(&mut changed, &[(b, 2), (d, 5)])?;
    let mut whole = tree()?;
    let rebuilt = apply(&mut whole, &[(a, 1), (b, 2), (c, 1), (d, 5)])?;
    if after != rebuilt || changed != whole {
        return Err(Failure::unequal("a tree changed in place, against one built whole from the final hashes", &(rebuilt, whole), &(after, changed)));
    }
    Ok(())
}

#[test]
fn immutable_a_changed_hash_changes_the_root_and_the_old_hash_gives_it_back() -> Result<(), Failure> {
    let [a, b, c] = units();
    let mut wall = tree()?;
    let before = apply(&mut wall, &[(a, 1), (b, 1), (c, 1)])?;
    let tampered = apply(&mut wall, &[(b, 99)])?;
    if tampered == before {
        return Err(Failure::unequal("the wall's root after a unit's hash changed", "another root", &tampered));
    }
    let restored = apply(&mut wall, &[(b, 1)])?;
    if restored != before {
        return Err(Failure::unequal("the root after the unit's own hash came back", &before, &restored));
    }
    Ok(())
}

#[test]
fn correct_a_batch_names_each_unit_once() -> Result<(), Failure> {
    let unit = id::issue();
    let one = Batch::of(Changed::new(unit, hash(1)?));
    let _two = fine("a batch of two units", one.clone().and(Changed::new(id::issue(), hash(1)?)))?;
    want("a unit twice in a batch", one.and(Changed::new(unit, hash(2)?)), &Refusal::UnitRepeatedInBatch)
}

#[test]
fn deterministic_the_acts_of_a_batch_joined_give_one_update_by_each_units_last_hash() -> Result<(), Failure> {
    let [a, b, c] = units();
    // Three acts of one batch: a and b, then b again and c, then a again.
    let joined = batch(&[(a, 1), (b, 1)])?.then(&batch(&[(b, 2), (c, 1)])?).then(&batch(&[(a, 3)])?);
    let mut once = tree()?;
    let one_update = fine("the joined batch", once.apply(&joined))?;
    let mut by_last = tree()?;
    let last_hashes = fine("each unit's last hash", by_last.apply(&batch(&[(a, 3), (b, 2), (c, 1)])?))?;
    if one_update != last_hashes || once != by_last {
        return Err(Failure::unequal("the update of the joined acts, against each unit's last hash", &(last_hashes, by_last), &(one_update, once)));
    }
    // The acts applied one after another reach the same root.
    let mut each = tree()?;
    let _first = apply(&mut each, &[(a, 1), (b, 1)])?;
    let _second = apply(&mut each, &[(b, 2), (c, 1)])?;
    let third = apply(&mut each, &[(a, 3)])?;
    if third != one_update.root() {
        return Err(Failure::unequal("the root of the acts one after another", &one_update.root(), &third));
    }
    Ok(())
}

#[test]
fn correct_a_batch_gives_the_changed_path_once() -> Result<(), Failure> {
    let [a, b] = units();
    let mut wall = tree()?;
    let applied = fine("one unit", wall.apply(&batch(&[(a, 1)])?))?;
    // A wall of one unit: its leaf alone, which is the root (Decided 2026-11-14a: a leaf stands where it is alone).
    if applied.path().len() != 1 {
        return Err(Failure::unequal("the nodes one unit changed", &1, &applied.path().len()));
    }
    let top: Vec<_> = applied.path().iter().filter(|node| Some(node.level()) == applied.path().iter().map(seal::wall_root::Node::level).max()).collect();
    if top.len() != 1 || top.first().map(|node| node.hash()) != Some(applied.root()) {
        return Err(Failure::unequal("the path's one top node", &applied.root(), &top));
    }
    // Two units: their two leaves and the one branch where their ids part, each once.
    let both = fine("two units", wall.apply(&batch(&[(a, 2), (b, 2)])?))?;
    let distinct: BTreeSet<_> = both.path().iter().map(|node| (node.level(), node.place())).collect();
    if distinct.len() != both.path().len() || both.path().len() != 3 {
        return Err(Failure::unequal("the nodes of two units and the distinct ones, a shared ancestor once", &(3, 3), &(both.path().len(), distinct.len())));
    }
    Ok(())
}
