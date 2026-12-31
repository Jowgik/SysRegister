//! Who is given a sensitive value opened: a read signed by a key of the wall's own rows is the service role and gets the value; a read
//! signed by a key the wall does not hold is ungranted and gets the sealed bytes; an erased value is refused by its own code.

use crate::common::{applied, run};
use crate::scene::{Scene, text};
use base::fact::{FactType, FactValue};
use base::id;
use engine::keys::ValueId;
use engine::opening::{Reader, Revealed, SealedRow};
use engine::refusal::Refusal;
use support::failure::Failure;
use trigger::claim::Received;
use trigger::key::{KeyNamed, OriginKey};

/// A read of the scene's wall signed by the world's own key.
fn by_the_wall_key(scene: &Scene) -> Result<Received, Failure> {
    Ok(scene.world.received()?.sign([0; 32], scene.world.action)?)
}

/// A read of the scene's wall signed by a key of the same origin that the wall's rows never began.
fn by_another_key(scene: &Scene) -> Result<Received, Failure> {
    let (origin, agent) = (scene.world.origin, scene.world.agent);
    let key = OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &[7; 32])?;
    Ok(scene.world.received_with(key)?.sign([0; 32], scene.world.action)?)
}

/// The micros of now, the time a front proves a read at.
fn now() -> Result<i64, Failure> {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
    Ok(i64::try_from(since.as_micros())?)
}

/// The fact rows of `note` as stored.
async fn rows(scene: &Scene, note: id::Uuid) -> Result<Vec<SealedRow>, Failure> {
    Ok(scene.lane.walls.current_facts(&scene.writer, note).await?.iter().map(SealedRow::of).collect())
}

#[test]
fn a_read_signed_by_a_key_of_the_wall_is_given_the_secret_opened() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (note, made) = scene.started("fine").await?;
        let stored = scene.lane.walls.current_facts(&scene.writer, note).await?;
        let sealed = stored.iter().find(|row| row.attribute() == scene.secret).ok_or_else(|| Failure::missing("secret row of the note", &stored))?;
        if sealed.value().fact_type() != FactType::Bytes {
            return Err(Failure::unequal("the type of the stored secret", &FactType::Bytes, &sealed.value().fact_type()));
        }
        let role = match scene.lane.walls.reader(&scene.writer, &by_the_wall_key(&scene)?, now()?).await? {
            Reader::Service(role) => role,
            Reader::Ungranted => return Err(Failure::unequal("the reader of a read signed by the wall's own key", "Service", &Reader::Ungranted)),
        };
        let revealed = scene.writer.reveal(&role, note, rows(&scene, note).await?).await?;
        let want = FactValue::text("fine")?;
        match revealed.value(made.transaction(), scene.secret) {
            Some(opened) if *opened == want => {}
            other => return Err(Failure::unequal("the secret opened", &want, &other)),
        }
        if revealed.value(made.transaction(), scene.state).is_some() {
            return Err(Failure::standing("opened values that are not sensitive", &[revealed.value(made.transaction(), scene.state)]));
        }
        // A secret stated again is a row of its own transaction, opened under its own key.
        let again = applied(scene.send(scene.states(note, text(scene.secret, "second words")?)?).await, "the secret is stated again")?;
        let revealed = scene.writer.reveal(&role, note, rows(&scene, note).await?).await?;
        let want = FactValue::text("second words")?;
        match revealed.value(again.transaction(), scene.secret) {
            Some(opened) if *opened == want => Ok(()),
            other => Err(Failure::unequal("the secret stated again, opened", &want, &other)),
        }
    })
}

#[test]
fn a_read_signed_by_a_key_the_wall_does_not_hold_is_given_the_sealed_bytes() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (_note, _made) = scene.started("fine").await?;
        match scene.lane.walls.reader(&scene.writer, &by_another_key(&scene)?, now()?).await? {
            Reader::Ungranted => {}
            Reader::Service(role) => return Err(Failure::unequal("the reader of a read signed by a key the wall never began", &Reader::Ungranted, &role)),
        }
        // The one value an ungranted reader is shown beside the rows opens nothing.
        let nothing = Revealed::nothing(scene.writer.wall());
        let shown = nothing.value(id::issue(), scene.secret);
        if shown.is_some() {
            return Err(Failure::standing("opened values shown to an ungranted reader", &[shown]));
        }
        Ok(())
    })
}

#[test]
fn a_role_proven_for_one_wall_opens_nothing_of_another() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let other = Scene::new().await?;
        let (note, _made) = scene.started("fine").await?;
        let role = match scene.lane.walls.reader(&scene.writer, &by_the_wall_key(&scene)?, now()?).await? {
            Reader::Service(role) => role,
            Reader::Ungranted => return Err(Failure::unequal("the reader of a read signed by the wall's own key", "Service", &Reader::Ungranted)),
        };
        match other.writer.reveal(&role, note, rows(&scene, note).await?).await {
            Err(Refusal::Trigger(trigger::refusal::Refusal::ClaimOfAnotherWall)) => Ok(()),
            outcome => Err(Failure::unrefused(&Refusal::Trigger(trigger::refusal::Refusal::ClaimOfAnotherWall), &outcome).within("a role of one wall used on another")),
        }
    })
}

#[test]
fn an_erased_secret_is_refused_by_its_own_code() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (note, made) = scene.started("fine").await?;
        let role = match scene.lane.walls.reader(&scene.writer, &by_the_wall_key(&scene)?, now()?).await? {
            Reader::Service(role) => role,
            Reader::Ungranted => return Err(Failure::unequal("the reader of a read signed by the wall's own key", "Service", &Reader::Ungranted)),
        };
        scene.lane.keys.erase(scene.writer.wall(), ValueId::fact(scene.writer.wall(), made.transaction(), note, scene.secret)).await?;
        match scene.writer.reveal(&role, note, rows(&scene, note).await?).await {
            Err(Refusal::ValueErased) => Ok(()),
            other => Err(Failure::unrefused(&Refusal::ValueErased, &other).within("an erased secret")),
        }
    })
}
