//! A database's URL holds its login's password, and a new key's answer its secret, so each is held as `Zeroizing`, which no `Debug` shows
//! and which is wiped when it is dropped, never as bare text: each door below compiles only for that type. Read in the crate
//! (`crates/serve/src/sealing/settings.rs`), since the settings' fields are private to it.

use crate::keeper::NewKeyAnswer;
use crate::{Front, sealing, settings};
use std::hint::black_box;
use zeroize::Zeroizing;

#[test]
fn enforced_a_new_keys_answer_holds_its_secret_as_a_secret() {
    let _door: fn(&NewKeyAnswer) -> &Zeroizing<String> = black_box(|answer| &answer.secret);
}

#[test]
fn enforced_the_fronts_settings_hold_each_database_url_as_a_secret() {
    let _door = black_box(|held: settings::Settings| -> [Zeroizing<String>; 3] { [held.sandbox, held.live, held.keys] });
}

#[test]
fn enforced_the_sealers_settings_hold_each_database_url_as_a_secret() {
    let _door = black_box(|held: sealing::Settings| -> [Zeroizing<String>; 3] { [held.sandbox, held.live, held.keys] });
}

#[test]
fn enforced_the_front_holds_the_sandbox_database_url_as_a_secret() {
    let _door: fn(&Front) -> &Zeroizing<String> = black_box(|front| &front.sandbox_url);
}
