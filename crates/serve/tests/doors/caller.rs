//! The telemetry's count of a held proof and its line in the request log take the caller that owns the key, the agent and the wall,
//! never the three as bare ids beside each other: each door below compiles only for that signature. Read in the crate
//! (`crates/serve/src/telemetry/logging.rs`), since both are private to it.

use crate::Front;
use crate::caller::Caller;
use crate::telemetry::{Entry, Used, WallCount};
use std::hint::black_box;

#[test]
fn enforced_a_held_proof_is_counted_for_its_caller() {
    let _door: fn(&mut WallCount, &Caller, &Used) = black_box(WallCount::proven);
}

#[test]
fn enforced_a_request_log_line_is_of_its_caller() {
    let _door = black_box(async |front: &Front, caller: &Caller, entry: &Entry, used: &Used| front.line_logged(caller, entry, used).await);
}
