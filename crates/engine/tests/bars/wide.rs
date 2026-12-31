//! Correct (bar 5) at the protocol's parameter count: the Postgres protocol states the number of a statement's parameters in
//! 16 bits (Bind, "Message Formats"), so one lookup can name at most 65,535 values; a statement wider than that is never sent
//! and is refused by its own code (JG638). No act reaches that width (`transaction::ceiling`); the round of 65,600 units this
//! file held is sent as acts within the ceilings in tests/act/wide.rs (Decided 2026-11-15e, 1).

use crate::common::{Failure, World, one, run};
use engine::refusal::Refusal;
use engine::store::Prepared;
use store::record::start::StartColumn;
use engine::read::Read;
use engine::walls::Walls;
use engine::writer::Writer;
use record::start::Start;
use base::id;
use store::stored::Cell;

/// The units a lookup of `width` ids names, read by the writer: the engine adds the wall's value to the ids, so the statement it
/// sends carries `width` plus one values.
async fn lookup_of(walls: &Walls, writer: &Writer, width: usize) -> Result<Vec<Start<base::mark::Read>>, Refusal> {
    let ids: Vec<Cell> = (0..width).map(|_n| Cell::Id(id::issue())).collect();
    walls.select::<Start<base::mark::Read>>(writer, &Read::<Start<base::mark::Read>>::of()?.among(StartColumn::Unit, ids)).await
}

#[test]
fn correct_a_statement_past_the_protocols_parameter_count_is_never_sent_and_one_at_it_is() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting();
        let (lane, writer) = one(&mut world).await?;
        let at = Prepared::PARAMETERS.checked_sub(1).ok_or(Failure::overflow("a count of parameters"))?;
        let found = lookup_of(&lane.walls, &writer, at).await?;
        if !found.is_empty() {
            return Err(Failure::unequal("the units named by the ids that with the wall make 65,535 parameters", "none", &found));
        }
        match lookup_of(&lane.walls, &writer, Prepared::PARAMETERS).await {
            Err(Refusal::StatementTooWide) => Ok(()),
            other => Err(Failure::unrefused(&Refusal::StatementTooWide, &other).within("65,536 parameters")),
        }
    })
}
