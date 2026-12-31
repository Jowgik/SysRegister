//! A fresh usher takes its wall from the open wall, never as a bare id beside its unit's: the door below compiles only for that
//! signature. Read in the crate (`crates/serve/src/app_users/usher.rs`), since the maker is private to it.

use crate::Opened;
use crate::app_users::terms::Terms;
use crate::app_users::usher::Usher;
use base::id::Uuid;
use contract::refusal::Refusal;
use std::hint::black_box;

#[test]
fn enforced_a_fresh_usher_takes_its_wall_from_the_open_wall() {
    let _door: fn(&Opened, Uuid, Terms) -> Result<Usher, Refusal> = black_box(Usher::drawn);
}
