//! Folding usage rows held as lines, the database path gap 1 takes.

use contract::usage::{Entry, Ledger, Line};
use support::failure::Failure;

#[test]
fn fold_lines_folds_present_head_store_and_unknown_without_it() -> Result<(), Failure> {
    let lines = vec![Line::new(10, Entry::HeadStoreBytes(42))];
    let folded = Ledger::fold_lines(&lines, 0, 100)?;
    if folded.head_store_bytes() != Some(42) {
        return Err(Failure::unequal("the head store's bytes", &Some(42), &folded.head_store_bytes()));
    }
    let unknown = Ledger::fold_lines(&[], 0, 100)?;
    if unknown.head_store_bytes().is_some() {
        return Err(Failure::unequal("the head store's bytes with no line", &None::<u64>, &unknown.head_store_bytes()));
    }
    if Ledger::fold_lines(&lines, 100, 0).is_ok() {
        return Err(Failure::missing("refusal of a backward period", &(100, 0)));
    }
    Ok(())
}
