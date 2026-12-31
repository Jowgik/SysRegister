//! A key's home takes the atom that owns the key's ids, never bare ids beside each other: each door below compiles only for that
//! signature. Read in the crate (`crates/serve/src/keys/environment_home.rs`), since a key's home is private to it.

use crate::Front;
use crate::deploy::Target;
use crate::keys::Home;
use crate::platform::ProductKeys;
use base::id::Uuid;
use contract::refusal::Refusal;
use std::hint::black_box;
use trigger::key::{HeldKey, KeySet};

#[test]
fn enforced_a_keys_home_takes_its_wall_from_the_key_set_and_its_id_from_the_held_key() {
    let _door: fn(&KeySet, &HeldKey) -> Result<Option<Home>, Refusal> = black_box(Front::home_holding);
}

#[test]
fn enforced_a_keys_environment_home_takes_the_held_key() {
    let _door = black_box(async |front: &Front, product: Uuid, keys: &ProductKeys, target: Target, key: &HeldKey| front.environment_home(product, keys, target, key).await);
}
