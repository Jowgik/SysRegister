//! An app user's ID token is held as `Zeroizing`, which no `Debug` shows and which is wiped when it is dropped, never as bare text: each
//! door below compiles only for that type. Read in the crate (`crates/contract/src/token/sign_in.rs`), since a sign-in's token is private
//! to it.

use crate::token::{SignIn, SignInBody};
use std::hint::black_box;
use zeroize::Zeroizing;

#[test]
fn enforced_a_sign_ins_body_holds_its_id_token_as_a_secret() {
    let _door: fn(&SignInBody) -> &Zeroizing<String> = black_box(|body| &body.token);
}

#[test]
fn enforced_a_sign_in_holds_its_id_token_as_a_secret() {
    let _door: fn(&SignIn) -> &Zeroizing<String> = black_box(|sign_in| &sign_in.token);
}
