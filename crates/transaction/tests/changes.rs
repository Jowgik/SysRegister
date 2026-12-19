//! Correct (bar 5) for rule 1, "A transaction exists only when something changes": the pure functions that say whether the
//! paths of a transaction move value and whether a transaction with no change is refused, each case beside its good case.

use base::id as measure;
use record::effect::Effect;
use record::path::Move;
use transaction::refusal::Refusal;
use transaction::{Paths, Required};
use base::id::{self, Uuid};

fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

fn effect_of(moves: Vec<Move>) -> Result<Effect, String> {
    let paths = record::path::Path::lines(moves).map_err(shown)?;
    paths.effect().map_err(shown)
}

fn step(measure: Uuid, minor: i64, from: Uuid, to: Uuid) -> Result<Move, String> {
    Move::declared(measure, base::amount::parse_minor(minor).map_err(shown)?, from, to).map_err(shown)
}

fn want(what: &str, got: Effect, wanted: Effect) -> Result<(), String> {
    if got == wanted { Ok(()) } else { Err(format!("{what}: want {wanted:?}, got {got:?}")) }
}

#[test]
fn correct_paths_that_leave_every_unit_as_it_was_move_no_value() -> Result<(), String> {
    let (gold, silver) = (measure::issue(), measure::issue());
    let (a, b) = (id::issue(), id::issue());
    want("no path", effect_of(Vec::new())?, Effect::Nothing)?;
    want("a path of 5 to itself and its opposite", effect_of(vec![step(gold, 5, a, a)?, step(gold, -5, a, a)?])?, Effect::Nothing)?;
    want("paths of zero between two units", effect_of(vec![step(gold, 0, a, b)?, step(gold, 0, b, a)?])?, Effect::Nothing)?;
    want("a path and its opposite, undoing each other", effect_of(vec![step(gold, 5, a, b)?, step(gold, -5, a, b)?])?, Effect::Nothing)?;
    want("the same, written the other way round", effect_of(vec![step(gold, 5, a, b)?, step(gold, 5, b, a)?, step(gold, -5, a, a)?, step(gold, -5, a, a)?])?, Effect::Nothing)?;
    want("a self path in two measures, each with its opposite", effect_of(vec![step(gold, 3, a, a)?, step(gold, -3, a, a)?, step(silver, 2, b, b)?, step(silver, -2, b, b)?])?, Effect::Nothing)?;
    want("5 and -5 between two units, a sale", effect_of(vec![step(gold, 5, a, b)?, step(gold, -5, b, a)?])?, Effect::Changes)?;
    want("a self path beside a real move", effect_of(vec![step(gold, 5, a, a)?, step(gold, -5, a, a)?, step(silver, 1, a, b)?, step(silver, -1, b, a)?])?, Effect::Changes)
}

#[test]
fn correct_a_transaction_that_changes_nothing_is_refused_by_its_own_code() -> Result<(), String> {
    if Effect::Changes.required() != Ok(()) {
        return Err(String::from("a transaction that changes something was refused"));
    }
    match Effect::Nothing.required() {
        Err(Refusal::ChangesNothing) if Refusal::ChangesNothing.code() == "JG512" => Ok(()),
        other => Err(format!("a transaction that changes nothing: want ChangesNothing (JG512), got {other:?}")),
    }
}
