//! Door 4, the trigger a command carries (design.md section 7, E1 "signed triggers"; section 6, step 1 "verify signature; parse";
//! section 11, "callers retry by key"). A caller holds a signed trigger and builds the command around it with the typed path.
//! The attacks: a trigger of one wall used on another, a trigger signed over one payload carried by a command that does
//! something else, and one trigger carried by two different commands. Each has its good case beside it.

use crate::common::{Mounting as _, World, ok, one, rows, run, two_walls};
use record::start::Start;
use store::record::start::StartColumn;
use engine::command::Command;
use engine::outcome::Outcome;
use support::failure::Failure;


#[test]
fn enforced_a_trigger_signed_for_one_wall_proves_nothing_in_another() -> Result<(), Failure> {
    run(async {
        let (world, other, _lane, here, there) = two_walls().await?;
        let unit = world.valued_starting(World::sides(true, true))?;
        // The good case: the trigger of this wall's world is proven by this wall's writer.
        ok(here.apply(world.starts(&unit)?).await, "a trigger sent to its own wall")?;
        // The attack: the other world's signed trigger sent to this wall's writer, and this world's to the other's.
        let theirs = other.valued_starting(World::sides(true, true))?;
        match here.apply(other.starts(&theirs)?).await {
            Ok(Outcome::Unproven(_)) | Err(_) => {}
            other_outcome => return Err(Failure::unequal("FAULT: the answer to a trigger signed for another wall", &"its refusal", &other_outcome)),
        }
        match there.apply(world.starts(&world.valued_starting(World::sides(true, true))?)?).await {
            Ok(Outcome::Unproven(_)) | Err(_) => Ok(()),
            other_outcome => Err(Failure::unequal("FAULT: the answer to a trigger signed for another wall", &"its refusal", &other_outcome)),
        }
    })
}

#[test]
fn enforced_a_trigger_signed_over_one_payload_cannot_carry_a_command_that_does_something_else() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (_lane, writer) = one(&mut world).await?;
        let (a, b) = (world.valued_starting(World::sides(false, true))?, world.valued_starting(World::sides(true, true))?);
        ok(writer.apply(world.command("two units", Vec::new())?.starting(a.clone()).starting(b.clone())).await, "two units")?;
        ok(writer.apply(world.change(a.unit(), 1_000)?).await, "a holds 1,000")?;
        // The trigger is signed over a note, the command it was made for, and the command it carries moves 900 from a to b.
        let signer = world.claimed(world.origin_key()?, base::id::issue(), Some("a-key"))?;
        let note = Command::new(signer, String::from("a note"), Vec::new())?;
        let proven = world.delivered(note)?.signed()?;
        let moves = vec![world.path(900, a.unit(), b.unit())?];
        let command = Command::new(proven, String::from("a transfer under a note"), moves)?;
        match writer.apply(command).await {
            Ok(Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => Ok(()),
            Ok(Outcome::Applied(done)) => Err(Failure::unequal("FAULT: a transfer of 900 carried by a trigger signed over a note", &"not Applied", &done)),
        }
    })
}

#[test]
fn enforced_one_trigger_carried_by_two_different_commands_is_not_answered_as_one_command() -> Result<(), Failure> {
    run(async {
        let mut world = World::mounting().with_nodes();
        let (lane, writer) = one(&mut world).await?;
        let signer = world.received_with(world.origin_key()?)?;
        let (first, second) = (world.valued_starting(World::sides(true, true))?, world.valued_starting(World::sides(true, true))?);
        let first_command = Command::new(signer, String::from("start the first"), Vec::new())?.starting(first);
        let proven = first_command.signed()?;
        ok(writer.apply(first_command).await, "the first command")?;
        let before = rows::<Start<base::mark::Read>>(&lane.walls, &writer, StartColumn::Table).await?.len();
        let answer = writer.apply(Command::new(proven, String::from("start the second"), Vec::new())?.starting(second.clone())).await;
        let after = rows::<Start<base::mark::Read>>(&lane.walls, &writer, StartColumn::Table).await?;
        let started = after.iter().any(|start| start.unit() == second.unit());
        match answer {
            Ok(Outcome::Applied(done)) if !started => Err(Failure::unequal(
                "FAULT: a second, different command under the first one's trigger, answered with its unit never started (the transaction, the units before, the units after)",
                &"not Applied",
                &(done.transaction(), before, after.len()),
            )),
            Ok(Outcome::Applied(_) | Outcome::Refused(_) | Outcome::Repeated(_) | Outcome::Unproven(_)) | Err(_) => Ok(()),
        }
    })
}
