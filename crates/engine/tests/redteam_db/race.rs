//! Concurrency against a kind version's move (promises 9 and 12; design.md 4.7: "a move, or a new version, is refused while any unit or
//! node breaks it"; section 8: "one writer per wall decides in memory"). Callers race the move of a wall to a version that has no draft
//! state against the starts of units in draft: whichever the writer takes first, the wall must not end holding a unit in a state the
//! version in force does not name. Repeated over fresh walls, each behind a barrier on a runtime of eight workers.

use crate::rig::{Rig, applied_count, raced, run, shown};
use engine::command::{Command, Starting};
use engine::outcome::Outcome;
use unit::access::Access;
use unit::records::{Entity, Sensitivity, Stateful};

#[test]
fn concurrent_a_move_that_removes_the_draft_state_racing_twelve_starts_in_draft_leaves_no_unit_in_a_state_the_wall_no_longer_names() -> Result<(), String> {
    run(8, async {
        let rig = Rig::open().await?;
        let attrs = rig.attrs.clone();
        let staged = Entity::new(attrs.state, "draft", Sensitivity::NotSensitive, Access::Open).and_then(|body| body.then("draft", "open")).and_then(|body| body.then("open", "closed")).map_err(shown)?;
        let opened = Entity::new(attrs.state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|body| body.then("open", "closed")).map_err(shown)?;
        let (first, second) = crate::rig::pair(rig.declares("staged", vec![staged, opened]).await?)?;
        let mut moved_first = 0_usize;
        for round in 0..8 {
            let wall = rig.under(&rig.project).await?;
            wall.does(wall.moves_to(&first)?, "the wall moves to version 1").await?;
            let mut commands: Vec<Command> = vec![wall.moves_to(&second)?];
            for _caller in 0..12 {
                let draft = Starting::of_version(&first.version).map_err(shown)?.stating(attrs.stated("draft")?);
                commands.push(wall.command("starts a staged unit in draft")?.starting(draft));
            }
            let answers = raced(&wall, commands).await?;
            let moved = matches!(answers.first(), Some(Ok(Outcome::Applied(_))));
            let started = applied_count(answers.get(1..).ok_or_else(|| String::from("no answers"))?);
            let standing = rig.units(&wall).await?;
            println!("round {round}: the move {}, {started} of 12 starts applied, {standing} units", if moved { "applied" } else { "refused" });
            if moved {
                moved_first = moved_first.checked_add(1).ok_or_else(|| String::from("a count at its end"))?;
                for start in rows_of_kind(&rig, &wall).await? {
                    let state = rig.state_of(&wall, start).await?;
                    if state == "draft" {
                        return Err(format!("WON: round {round}: the wall moved to the version that names no draft and holds the unit {start} in draft"));
                    }
                }
            }
            rig.audit(&wall).await?;
        }
        println!("the move was taken before every start in {moved_first} of 8 rounds");
        Ok(())
    })
}

/// The units of the kind `staged` the wall holds: every start row but the first agent's.
async fn rows_of_kind(rig: &Rig, wall: &crate::rig::Wall) -> Result<Vec<base::id::Uuid>, String> {
    let starts: Vec<record::start::Start<base::mark::Read>> = crate::rig::rows(&rig.walls, &wall.writer).await?;
    Ok(starts.iter().filter(|start| start.under().name() == "staged").map(record::start::Start::unit).collect())
}
