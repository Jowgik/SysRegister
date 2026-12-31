//! The maker of a holding row takes the nets that own the wall and the transaction, never the two as bare ids: the door below
//! compiles only for that signature. Read in the crate (`crates/record/src/value.rs`), since the maker is private to it.

use crate::path::Nets;
use crate::value::{Holding, HoldingRow};
use base::id::Uuid;
use std::hint::black_box;

#[test]
fn enforced_a_holding_row_takes_its_wall_and_transaction_from_the_nets() {
    let _door: fn(&Nets, Uuid, i64, i64, &Holding) -> HoldingRow = black_box(HoldingRow::recorded);
}
