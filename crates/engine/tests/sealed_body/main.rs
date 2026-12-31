//! Whether a sensitive value sent in a written (JSON body) act is stored as plaintext (docs/design.md section 10: "Sensitive values
//! are ciphertext under their own key"; ADR 0012). The scene is the `sealed_read` scene, shared by path, not copied: the kind Note with
//! a sensitive fact `secret`. A body that starts a note with a known secret is signed and applied; the stored command row
//! (`commands.command`, read as `CommandRow`) and the stored fact row (`FactRow`) are read back through the engine's store types and
//! searched for the secret's exact bytes. A typed command that starts a note is the comparison: its command row is encoded sealed
//! (`Command::encode_sealed`). The search is held by a control: the body's reason, which no kind marks sensitive, is found in the
//! same row, so a search that reads nothing cannot pass. No assert macro (clippy.toml): each check returns `Result<(), Failure>`.

#[path = "../sealed_read/common.rs"]
mod common;
#[path = "../sealed_read/scene.rs"]
mod scene;

use crate::common::{World, applied, rows, run, said};
use crate::scene::{Scene, text};
use action::operation::Operation;
use base::fact::FactType;
use base::id::Uuid;
use base::mark::Read;
use engine::command::{Unparsed, Written};
use engine::recorded::row::{CommandColumn, CommandRow};
use record::fact::FactRow;
use serde_json::json;
use support::failure::Failure;

/// The secret a written body states: bytes that appear nowhere else in the scene.
const WRITTEN_SECRET: &str = "sealed-body-written-secret-9c41f";

/// The reason a written body gives: not sensitive, so it is the control that the search reads the stored bytes.
const WRITTEN_REASON: &str = "sealed-body-written-reason-5e27a";

/// The secret a typed command states: bytes that appear nowhere else in the scene.
const TYPED_SECRET: &str = "sealed-body-typed-secret-3b80d";

/// The secret a typed change states again: bytes that appear nowhere else in the scene.
const TYPED_AGAIN: &str = "sealed-body-typed-again-71e2c";

/// A body of the current contract that starts one note, open, its secret `secret`, for the reason `reason`.
fn start_body(scene: &Scene, reason: &str, secret: &str) -> Result<String, Failure> {
    let body = json!({
        "reason": reason,
        "declarations": [],
        "kinds_declared": [],
        "nodes_begun": [],
        "transfers": [],
        "starts": [{
            "kind": scene::NOTE,
            "version": 1_i32,
            "facts": [
                {"attribute": scene.state.to_string(), "value": {"type": "text", "value": "open"}, "stance": "assert"},
                {"attribute": scene.secret.to_string(), "value": {"type": "text", "value": secret}, "stance": "assert"},
            ],
        }],
        "changes": [],
        "reads": [],
        "joins": [],
        "leaves": [],
        "keys_begun": [],
        "keys_ended": [],
        "trigger_facts": [],
        "trigger_under": "generic",
        "action_facts": [],
        "transaction_facts": [],
        "transaction_under": "generic",
        "call": "nothing",
        "erasures": [],
    });
    Ok(serde_json::to_string(&body)?)
}

/// The command that carries `body`, signed by the world's origin over the hash of its exact bytes, naming the operation Start.
fn signed(world: &World, body: &str) -> Result<Unparsed, Failure> {
    let bytes = body.as_bytes().to_vec();
    let received = world.received()?.sign(Written::hash_of(&bytes)?, Operation::Start.action()?)?;
    Ok(Unparsed::new(received, bytes))
}

/// Whether `held` holds the exact bytes of `marker` anywhere.
fn holds(held: &[u8], marker: &str) -> bool {
    held.windows(marker.len()).any(|window| window == marker.as_bytes())
}

/// The stored command row of the act that made the transaction `tx`, read through the engine's store type.
async fn command_row(scene: &Scene, tx: Uuid) -> Result<CommandRow<Read>, Failure> {
    let commands: Vec<CommandRow<Read>> = rows(&scene.lane.walls, &scene.writer, CommandColumn::Table).await?;
    commands.into_iter().find(|row| row.tx() == tx).ok_or_else(|| Failure::missing("stored command row of the transaction", &tx))
}

/// The stored fact rows of the secret the transaction `tx` stated, read through the engine's store type.
async fn secret_rows(scene: &Scene, tx: Uuid) -> Result<Vec<FactRow<Read>>, Failure> {
    let facts: Vec<FactRow<Read>> = rows(&scene.lane.walls, &scene.writer, store::record::fact::FactColumn::Table).await?;
    Ok(facts.into_iter().filter(|row| row.tx() == tx && row.attribute() == scene.secret).collect())
}

/// The scene with one written body applied: the transaction it made.
async fn written(scene: &Scene) -> Result<Uuid, Failure> {
    let body = start_body(scene, WRITTEN_REASON, WRITTEN_SECRET)?;
    if !holds(body.as_bytes(), WRITTEN_SECRET) {
        return Err(Failure::missing("secret's bytes, without which the search measures nothing,", &body));
    }
    let got = scene.writer.apply(signed(&scene.world, &body)?).await;
    support::note!("sealed_body: the written body that starts a note: {}", said(&got));
    Ok(applied(got, "the written body that starts a note")?.transaction())
}

#[test]
fn private_a_written_body_stores_no_plaintext_of_its_sensitive_fact_in_its_command_row() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let tx = written(&scene).await?;
        let row = command_row(&scene, tx).await?;
        let stored = row.stored();
        let reason_found = holds(stored, WRITTEN_REASON);
        let secret_found = holds(stored, WRITTEN_SECRET);
        support::note!("sealed_body: written act {tx}: commands.command is {} bytes; reason (not sensitive) found: {reason_found}; secret (sensitive) found: {secret_found}", stored.len());
        if !reason_found {
            return Err(Failure::missing("reason of the body, the control that the search reads the stored command row,", stored));
        }
        if secret_found {
            return Err(Failure::standing("sensitive values held as plaintext by the stored command row of the written act", &[WRITTEN_SECRET]));
        }
        Ok(())
    })
}

#[test]
fn private_the_fact_row_a_written_body_starts_holds_its_sensitive_value_as_ciphertext() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let tx = written(&scene).await?;
        let secrets = secret_rows(&scene, tx).await?;
        let row = secrets.first().ok_or_else(|| Failure::missing("row of the secret stored by the written act", &tx))?;
        let held = row.value();
        let bytes = held.bytes_or(()).map_err(|()| Failure::unequal("the type of the stored secret of the written act", &FactType::Bytes, &held.fact_type()))?;
        support::note!("sealed_body: written act {tx}: facts.value of the secret is {:?}, {} bytes, first byte {:?}, plaintext found: {}", held.fact_type(), bytes.len(), bytes.first(), holds(bytes, WRITTEN_SECRET));
        if held.fact_type() != FactType::Bytes || bytes.first() != Some(&1) {
            return Err(Failure::unequal("the type and first byte of the stored secret of the written act", &(FactType::Bytes, Some(1)), held));
        }
        if holds(bytes, WRITTEN_SECRET) {
            return Err(Failure::standing("secrets held as plaintext by the stored fact row of the written act", &[WRITTEN_SECRET]));
        }
        Ok(())
    })
}

#[test]
fn private_a_typed_command_stores_its_sensitive_fact_sealed_in_its_command_row() -> Result<(), Failure> {
    run(async {
        let scene = Scene::new().await?;
        let (note, made) = scene.started(TYPED_SECRET).await?;
        let tx = made.transaction();
        let row = command_row(&scene, tx).await?;
        let stored = row.stored();
        let secret_found = holds(stored, TYPED_SECRET);
        support::note!("sealed_body: typed act {tx}: commands.command is {} bytes; secret (sensitive) found: {secret_found}", stored.len());
        if secret_found {
            return Err(Failure::standing("sensitive values held as plaintext by the stored command row of the typed act", &[TYPED_SECRET]));
        }
        let secrets = secret_rows(&scene, tx).await?;
        let fact = secrets.first().ok_or_else(|| Failure::missing("row of the secret stored by the typed act", &tx))?;
        if fact.value().fact_type() != FactType::Bytes {
            return Err(Failure::unequal("the type of the stored secret of the typed act", &FactType::Bytes, &fact.value().fact_type()));
        }
        // A typed change that states the secret again is sealed in its command row the same way.
        let again = applied(scene.send(scene.states(note, text(scene.secret, TYPED_AGAIN)?)?).await, "the secret is stated again")?.transaction();
        let changed = command_row(&scene, again).await?;
        let again_found = holds(changed.stored(), TYPED_AGAIN);
        support::note!("sealed_body: typed change {again}: commands.command is {} bytes; secret (sensitive) found: {again_found}", changed.stored().len());
        if again_found {
            return Err(Failure::standing("sensitive values held as plaintext by the stored command row of the typed change", &[TYPED_AGAIN]));
        }
        Ok(())
    })
}
