//! The maker of a path's row takes the body that owns the wall and the transaction's id, never the two as bare ids: the door below
//! compiles only for that signature. Read in the crate (`crates/transaction/src/lib.rs`), since the maker is private to it.

use crate::body::Body;
use crate::path::Row;
use record::path::Path;

/// The maker, for a path lent for `'a`.
fn door<'a>() -> fn(&Body<()>, &'a Path) -> Row<'a> {
    Row::of::<()>
}

#[test]
fn enforced_a_path_row_takes_its_wall_and_transaction_from_the_body() {
    let _door = door();
}
