//! A wall's platform administration agent takes its product from the keeper and its wall from the open wall, never the two as bare ids
//! beside each other: the door below compiles only for that signature. Read in the crate
//! (`crates/serve/src/platform/administration.rs`), since the maker is private to it.

use crate::keeper::Keeper;
use crate::{Front, Opened};
use std::hint::black_box;

#[test]
fn enforced_an_administration_agent_takes_its_product_from_the_keeper_and_its_wall_from_the_open_wall() {
    let _door = black_box(async |front: &Front, keeper: &Keeper, opened: &Opened| front.administrator_held(keeper, opened).await);
}
