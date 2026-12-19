//! Erasure as a typed request (ADR 0012): it names a unit and its sensitive facts; the writer refuses it whole when a fact named is
//! not marked sensitive by a kind in force, destroying no key; otherwise every key of every row of the facts named is destroyed in
//! the key service, and a later read of them answers the erased case, never plaintext.

use crate::common::{applied, run, shown};
use crate::scene::{Scene, text};
use base::fact::FactValue;
use engine::keys::Erasure;
use engine::opening::{Reader, SealedRow};
use engine::refusal::Refusal;
use engine::opening::ServiceRole;

/// The service role of the scene's wall: a read signed by the world's own key.
async fn role(scene: &Scene) -> Result<ServiceRole, String> {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(shown)?;
    let now = i64::try_from(since.as_micros()).map_err(shown)?;
    let signed = scene.world.received()?.sign([0; 32], scene.world.action).map_err(shown)?;
    match scene.lane.walls.reader(&scene.writer, &signed, now).await.map_err(shown)? {
        Reader::Service(role) => Ok(role),
        Reader::Ungranted => Err(String::from("a read signed by the wall's own key: want the service role, got ungranted")),
    }
}

/// The fact rows of `note` as stored.
async fn rows(scene: &Scene, note: base::id::Uuid) -> Result<Vec<SealedRow>, String> {
    Ok(scene.lane.walls.current_facts(&scene.writer, note).await.map_err(shown)?.iter().map(SealedRow::of).collect())
}

#[test]
fn private_an_erasure_naming_a_fact_no_kind_marks_sensitive_is_refused_whole_and_destroys_no_key() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let (note, made) = scene.started("fine").await?;
        let role = role(&scene).await?;
        match scene.writer.erase(scene.world.agent, Erasure::of(note, scene.secret, [scene.state])).await {
            Err(Refusal::EraseNotSensitive) => {}
            other => return Err(format!("an erasure naming the unmarked state beside the secret: want EraseNotSensitive JG813, got {other:?}")),
        }
        // Refused whole: the secret named beside the state keeps its key and still opens.
        let revealed = scene.writer.reveal(&role, note, rows(&scene, note).await?).await.map_err(shown)?;
        let want = FactValue::text("fine").map_err(shown)?;
        match revealed.value(made.transaction(), scene.secret) {
            Some(opened) if *opened == want => Ok(()),
            other => Err(format!("the secret after a refused erasure: want \"fine\" opened, got {other:?}")),
        }
    })
}

#[test]
fn private_an_erasure_of_a_sensitive_fact_destroys_the_key_of_every_row_of_it_and_a_read_answers_erased() -> Result<(), String> {
    run(async {
        let scene = Scene::new().await?;
        let (note, _made) = scene.started("fine").await?;
        let _again = applied(scene.send(scene.states(note, text(scene.secret, "second words")?)?).await, "the secret is stated again")?;
        let role = role(&scene).await?;
        match scene.writer.erase(scene.world.agent, Erasure::of(note, scene.secret, [])).await {
            Ok(2) => {}
            other => return Err(format!("the erasure of a secret stated twice: want the keys of 2 rows destroyed, got {other:?}")),
        }
        match scene.writer.reveal(&role, note, rows(&scene, note).await?).await {
            Err(Refusal::ValueErased) => Ok(()),
            other => Err(format!("a read of the erased secret: want ValueErased JG691, got {other:?}")),
        }
    })
}
