//! A personal call argument is stored sealed under the key of its sensitive fact attribute, owned by the wall, so the command row
//! holds no plaintext and an erasure naming that fact destroys the argument's key (ADR 0012; defects.md row 119). The operation
//! kind `scribble` starts a note with the argument `secret` bound to the note's sensitive `secret` attribute. No assert macro
//! (clippy.toml): each check returns `Result<(), Failure>`.

use action::operation::Operation;
use base::fact::FactValue;
use base::id::{self, Uuid};
use base::mark::Read;
use engine::command::Declare;
use engine::declaration::fact::FactDeclaration;
use engine::keys::{Erasure, ValueId};
use engine::recorded::row::{CommandColumn, CommandRow};
use engine::writer::{Clock, Writer};
use fixture::carry::carry;
use fixture::lane::{lane, rows};
use fixture::outcome::{applied, ok, run};
use fixture::world::World;
use record::fact::FactRow;
use support::failure::Failure;
use unit::access::Access;
use unit::operations::{Bound, Operation as Kind};
use unit::records::{Entity, Sensitivity, Stateful};
use unit::shelf::Shelf;

const NOTE: &str = "note";
const SCRIBBLE: &str = "scribble";
const SECRET: &str = "call-argument-secret-2f9a";

fn note_body(state: Uuid, secret: Uuid) -> Result<Entity, Failure> {
    Ok(Entity::new(state, "open", Sensitivity::NotSensitive, Access::Open).and_then(|kind| kind.with(secret, Sensitivity::Sensitive))?)
}

async fn holding() -> Result<(fixture::lane::Lane, World, Writer, Uuid, Uuid), Failure> {
    let lane = lane().await.map_err(|failure| failure.within("the lane"))?;
    let (state, secret) = (id::issue(), id::issue());
    let mut world = World::generic();
    world.attribute = state;
    let (project, pwriter, defines) = lane.found_project(world.project_world(), Clock::System).await.map_err(|failure| failure.within("the project is founded"))?;
    let declare = |attribute: Uuid| FactDeclaration::parse(&attribute.to_string(), &World::any_text()).map(Declare::Fact);
    ok(pwriter.apply(project.declaring("declares the secret the note kind names")?.declaring(declare(secret)?)).await, "the project declares the secret")?;
    let (_shelf, note) = Shelf::<Entity>::of(pwriter.wall()).declared(NOTE, note_body(state, secret)?)?;
    let steps = vec![Bound::start("note_unit", NOTE, &[(secret, "secret")])?];
    let scribble = Kind::declared(&[("secret", unit::operations::ParameterType::Fact(base::fact::FactType::Text))], Operation::Start, steps, &[])?;
    let (_ops, scribble) = Shelf::<Kind>::of(pwriter.wall()).declared(SCRIBBLE, scribble)?;
    let standing = [FactDeclaration::parse(&state.to_string(), &World::any_text())?, FactDeclaration::parse(&secret.to_string(), &World::any_text())?];
    let declared_note = defines.defines(&note, &standing)?;
    let note_act = applied(pwriter.apply(carry(&project, &declared_note)?).await, "the project declares the note kind")?.transaction();
    let declared_scribble = defines.defines(&scribble, &standing)?;
    let scribble_act = applied(pwriter.apply(carry(&project, &declared_scribble)?).await, "the project declares the operation kind")?.transaction();
    let writer = lane.found_under(&defines, &mut world, Clock::System).await.map_err(|failure| failure.within("the wall is founded under the project"))?;
    ok(writer.apply(world.bootstrap()?.declaring(declare(secret)?)).await, "the wall declares the secret")?;
    let sealer = support::project::sealer_of(pwriter.wall());
    let sealed_note = support::declared_by(&lane.walls, &pwriter, note_act, &sealer).await.map_err(|failure| failure.within("the sealed act of the note kind"))?;
    let moved_note = defines.moved(&note, sealed_note, &standing)?;
    ok(writer.apply(carry(&world, &moved_note)?).await, "the wall moves to the note kind")?;
    let sealed_scribble = support::declared_by(&lane.walls, &pwriter, scribble_act, &sealer).await.map_err(|failure| failure.within("the sealed act of the operation kind"))?;
    let moved_scribble = defines.moved(&scribble, sealed_scribble, &standing)?;
    ok(writer.apply(carry(&world, &moved_scribble)?).await, "the wall moves to the operation kind")?;
    Ok((lane, world, writer, state, secret))
}

fn holds(held: &[u8], marker: &str) -> bool {
    held.windows(marker.len()).any(|window| window == marker.as_bytes())
}

#[test]
fn private_a_call_argument_is_sealed_under_its_fact_attribute_and_erased_with_it() -> Result<(), Failure> {
    run(async {
        let (lane, world, writer, _state, secret) = holding().await?;
        let value = FactValue::text(SECRET)?;
        let command = world.command("calls the scribble operation", Vec::new())?.calling(SCRIBBLE, 1, Operation::Start, &[("secret", value)])?;
        let made = applied(writer.apply(command).await, "the scribble operation is called")?;
        let tx = made.transaction();
        let commands: Vec<CommandRow<Read>> = rows(&lane.walls, &writer, CommandColumn::Table).await.map_err(|failure| failure.within("the command rows"))?;
        let row = commands.into_iter().find(|row| row.tx() == tx).ok_or_else(|| Failure::missing("stored command row of the transaction", &tx))?;
        if holds(row.stored(), SECRET) {
            return Err(Failure::unequal("the stored command row of the call", "no plaintext of its personal argument", row.stored()));
        }
        let wanted = ValueId::command_fact(writer.wall(), tx, secret);
        let owned = lane.keys.owned(writer.wall(), writer.wall(), secret).await.map_err(|refusal| Failure::from(refusal).within("the keys owned before the erasure"))?;
        if !owned.contains(&wanted) {
            return Err(Failure::unequal("the call argument key among those the wall owns", &wanted, &owned));
        }
        let facts: Vec<FactRow<Read>> = rows(&lane.walls, &writer, store::record::fact::FactColumn::Table).await.map_err(|failure| failure.within("the fact rows"))?;
        let stated = facts.iter().find(|row| row.tx() == tx && row.attribute() == secret).ok_or_else(|| Failure::missing("fact row of the secret in the transaction", &tx))?;
        let _erased = writer.erase(world.agent, Erasure::of(stated.unit(), secret, [])).await.map_err(|refusal| Failure::from(refusal).within("the erasure"))?;
        let left = lane.keys.owned(writer.wall(), writer.wall(), secret).await.map_err(|refusal| Failure::from(refusal).within("the keys owned after the erasure"))?;
        if !left.is_empty() {
            return Err(Failure::unequal("the call argument keys of the secret the wall owns after its erasure", "none", &left));
        }
        Ok(())
    })
}
