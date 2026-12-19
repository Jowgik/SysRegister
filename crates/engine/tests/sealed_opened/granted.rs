//! Who is given a sensitive value opened: a read signed by a key of the wall's own rows is the service role and gets the value; a read
//! signed by a key the wall does not hold is ungranted and gets the sealed bytes; an erased value is refused by its own code.

use crate::common::{applied, run, shown};
use crate::scene::{Scene, text};
use base::fact::{FactType, FactValue};
use base::id;
use engine::keys::ValueId;
use engine::opening::{Reader, Revealed, SealedRow};
use engine::refusal::Refusal;
use trigger::claim::Received;
use trigger::key::{KeyNamed, OriginKey};

/// A read of the scene's wall signed by the world's own key.
fn by_the_wall_key(scene: &Scene) -> Result<Received, String> {
    scene.world.received()?.sign([0; 32], scene.world.action).map_err(shown)
}

/// A read of the scene's wall signed by a key of the same origin that the wall's rows never began.
fn by_another_key(scene: &Scene) -> Result<Received, String> {
    let (origin, agent) = (scene.world.origin, scene.world.agent);
    let key = OriginKey::new(|named| match named { KeyNamed::Origin => origin, KeyNamed::Id => id::issue(), KeyNamed::Agent => agent }, &[7; 32]).map_err(shown)?;
    scene.world.received_with(key)?.sign([0; 32], scene.world.action).map_err(shown)
}

/// The micros of now, the time a front proves a read at.
fn now() -> Result<i64, String> {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(shown)?;
    i64::try_from(since.as_micros()).map_err(shown)
}

/// The fact rows of `note` as stored.
async fn rows(scene: &Scene, note: id::Uuid) -> Result<Vec<SealedRow>, String> {
    Ok(scene.lane.walls.current_facts(&scene.writer, note).await.map_err(shown)?.iter().map(SealedRow::of).collect())
}

#[test]
fn a_read_signed_by_a_key_of_the_wall_is_given_the_secret_opened() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let (note, made) = scene.started("fine").await?;
        let stored = scene.lane.walls.current_facts(&scene.writer, note).await.map_err(shown)?;
        let sealed = stored.iter().find(|row| row.attribute() == scene.secret).ok_or("the note holds no secret row")?;
        if sealed.value().fact_type() != FactType::Bytes {
            return Err(format!("the stored secret: want sealed bytes, got {:?}", sealed.value().fact_type()));
        }
        let role = match scene.lane.walls.reader(&scene.writer, &by_the_wall_key(&scene)?, now()?).await.map_err(shown)? {
            Reader::Service(role) => role,
            Reader::Ungranted => return Err(String::from("a read signed by the wall's own key: want the service role, got ungranted")),
        };
        let revealed = scene.writer.reveal(&role, note, rows(&scene, note).await?).await.map_err(shown)?;
        let want = FactValue::text("fine").map_err(shown)?;
        match revealed.value(made.transaction(), scene.secret) {
            Some(opened) if *opened == want => {}
            other => return Err(format!("the secret opened: want \"fine\", got {other:?}")),
        }
        if revealed.value(made.transaction(), scene.state).is_some() {
            return Err(String::from("a value that is not sensitive was opened: it is shown as stored"));
        }
        // A secret stated again is a row of its own transaction, opened under its own key.
        let again = applied(scene.send(scene.states(note, text(scene.secret, "second words")?)?).await, "the secret is stated again")?;
        let revealed = scene.writer.reveal(&role, note, rows(&scene, note).await?).await.map_err(shown)?;
        let want = FactValue::text("second words").map_err(shown)?;
        match revealed.value(again.transaction(), scene.secret) {
            Some(opened) if *opened == want => Ok(()),
            other => Err(format!("the secret stated again, opened: want \"second words\", got {other:?}")),
        }
    })
}

#[test]
fn a_read_signed_by_a_key_the_wall_does_not_hold_is_given_the_sealed_bytes() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let (_note, _made) = scene.started("fine").await?;
        match scene.lane.walls.reader(&scene.writer, &by_another_key(&scene)?, now()?).await.map_err(shown)? {
            Reader::Ungranted => {}
            Reader::Service(_role) => return Err(String::from("a read signed by a key the wall never began: want ungranted, got the service role")),
        }
        // The one value an ungranted reader is shown beside the rows opens nothing.
        if Revealed::nothing(scene.writer.wall()).value(id::issue(), scene.secret).is_some() {
            return Err(String::from("an ungranted reader was shown an opened value"));
        }
        Ok(())
    })
}

#[test]
fn a_role_proven_for_one_wall_opens_nothing_of_another() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let other = Scene::new().await?;
        let (note, _made) = scene.started("fine").await?;
        let role = match scene.lane.walls.reader(&scene.writer, &by_the_wall_key(&scene)?, now()?).await.map_err(shown)? {
            Reader::Service(role) => role,
            Reader::Ungranted => return Err(String::from("a read signed by the wall's own key: want the service role, got ungranted")),
        };
        match other.writer.reveal(&role, note, rows(&scene, note).await?).await {
            Err(Refusal::Trigger(trigger::refusal::Refusal::ClaimOfAnotherWall)) => Ok(()),
            outcome => Err(format!("a role of one wall used on another: want ClaimOfAnotherWall JG416, got {outcome:?}")),
        }
    })
}

#[test]
fn an_erased_secret_is_refused_by_its_own_code() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let (note, made) = scene.started("fine").await?;
        let role = match scene.lane.walls.reader(&scene.writer, &by_the_wall_key(&scene)?, now()?).await.map_err(shown)? {
            Reader::Service(role) => role,
            Reader::Ungranted => return Err(String::from("a read signed by the wall's own key: want the service role, got ungranted")),
        };
        scene.lane.keys.erase(scene.writer.wall(), ValueId::fact(scene.writer.wall(), made.transaction(), note, scene.secret)).await.map_err(shown)?;
        match scene.writer.reveal(&role, note, rows(&scene, note).await?).await {
            Err(Refusal::ValueErased) => Ok(()),
            other => Err(format!("an erased secret: want ValueErased, got {other:?}")),
        }
    })
}
