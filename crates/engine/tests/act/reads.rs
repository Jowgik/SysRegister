//! The public read is held to the wall it reads (core-rules.md, bars 6 and 8; design.md E6): the engine adds the wall's predicate
//! to the statement, so a read by one wall's writer returns none of another wall's rows, beside the read that returns its own.

use crate::common::{ActWorld, World, count, found, lane_of, ok, rows, run};
use support::failure::Failure;
use action::operation::Operation;
use record::start::Start;
use store::record::start::StartColumn;

const ALL: [Operation; 2] = [Operation::Declare, Operation::Start];

#[test]
fn isolated_a_read_on_one_wall_returns_none_of_another_walls_rows_beside_its_own() -> Result<(), Failure> {
    run(async {
        let lane = lane_of(4).await?;
        let first = found(&lane, World::new(), &ALL).await?;
        let second = found(&lane, World::new(), &ALL).await?;
        let mut units = Vec::new();
        for held in [&first, &second] {
            ok(held.writer.apply(held.world.bootstrap()?).await, "declare")?;
            let starting = held.world.starting()?;
            ok(held.writer.apply(held.world.starts(&starting)?).await, "a start")?;
            units.push(starting.unit());
        }
        let (own, other) = match units.as_slice() {
            [one, two] => (*one, *two),
            started => return Err(Failure::unequal("the units two walls started, one each", &2, started)),
        };
        // Its good case: the read of the first wall returns the unit the first wall started, every row on that wall.
        let read: Vec<Start<base::mark::Read>> = rows(&lane.walls, &first.writer, StartColumn::Table).await?;
        if !read.iter().any(|row| row.unit() == own) || read.iter().any(|row| row.wall() != first.writer.wall()) {
            return Err(Failure::unequal("the first wall's read, its own unit and no row of another wall", &own, &read));
        }
        // Its refusal: the unit of the second wall is in the table, and the read of the first wall does not return it.
        if read.iter().any(|row| row.unit() == other) {
            return Err(Failure::unequal("the units of the second wall in a read of the first", &"none", &other));
        }
        let from_second: Vec<Start<base::mark::Read>> = rows(&lane.walls, &second.writer, StartColumn::Table).await?;
        if !from_second.iter().any(|row| row.unit() == other) || from_second.iter().any(|row| row.unit() == own) {
            return Err(Failure::unequal("the second wall's read, its own unit and not the first's", &(other, own), &from_second));
        }
        // A count is held the same way: each wall's count is its own rows.
        let (a, b) = (count(&lane.walls, &first.writer, StartColumn::Table).await?, count(&lane.walls, &second.writer, StartColumn::Table).await?);
        if a != i64::try_from(read.len())? || b != i64::try_from(from_second.len())? {
            return Err(Failure::unequal("the counts of the two walls, the rows read of each", &(read.len(), from_second.len()), &(a, b)));
        }
        Ok(())
    })
}
