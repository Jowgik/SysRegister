//! A start's or a change's holdings, made as the engine makes them: from the nets of the paths of its transaction
//! (design.md, section 5: a holding changes only by the paths of a transaction). A unit given value is given it by a path from
//! a unit that may owe and hold, so the holdings are those `Holdings::of` makes from the nets of `Transaction::lines`.

use base::id::{self, Uuid};
use record::line::Lines;
use record::refusal::Refusal;
use record::value::{Holding, Holdings, Permit, Sides};
use record::path::{Move, Nets};
use std::collections::BTreeMap;
use transaction::Header;

/// The holdings the paths of the transaction `by` leave: each of `minors` moved in `measure` from a unit that may owe and
/// hold to `unit` (a negative number takes it out of `unit`), `unit` under `sides` and holding `before` (no entry for a
/// holding never opened). The outer result is the building of the inputs, the inner one the record unit's own: what the
/// holdings refuse.
pub(crate) fn holdings(
    by: &Header<engine::cause::Cause, base::mark::Lent>,
    unit: Uuid,
    sides: Sides,
    measure: Uuid,
    minors: &[i64],
    before: &BTreeMap<(Uuid, Uuid), Holding>,
) -> Result<Result<Holdings, Refusal>, String> {
    let source = id::issue();
    let mut moves = Vec::new();
    for minor in minors {
        let amount = base::amount::parse_minor(*minor).map_err(|r| format!("an amount refused: {r:?}"))?;
        moves.push(Move::declared(measure, amount, source, unit).map_err(|r| format!("a move refused: {r:?}"))?);
    }
    let paths = record::path::Path::lines(moves).map_err(|r| format!("paths refused: {r:?}"))?;
    let nets = Nets::of(by.wall(), by.id(), &paths).map_err(|r| format!("nets refused: {r:?}"))?;
    let owing = Sides::declare(Permit::Allowed, Permit::Allowed);
    let sides_of = BTreeMap::from([(unit, sides), (source, owing)]);
    Ok(Holdings::of(&nets, &sides_of, before, &mut Lines::begin()))
}
