//! The writing of a deploy call's body.

use super::asked::Deploy;
use super::target::Target;
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire::{self, ProofBody};
use engine::command::Command;
use serde_json::{Value, json};
use trigger::claim::Received;

impl Deploy {
    /// The body of a call of the deploy route, as the route's one parser reads it: the file's text, the environment and its wall, the two
    /// proofs (the project's key's and the wall's key's, over `asked`) and the acts signed so far, each for its wall.
    ///
    /// # Errors
    /// The engine's refusal of a command's bytes.
    pub fn request(definitions: &str, target: Target, wall: Uuid, project_proof: &Received, wall_proof: &Received, acts: &[(Uuid, Command)]) -> Result<Value, Refusal> {
        let mut signed = Vec::with_capacity(acts.len());
        for (act_wall, command) in acts {
            signed.push(json!({"wall": act_wall.to_string(), "command": wire::base64(&command.encode()?)}));
        }
        Ok(json!({
            "definitions": definitions,
            "environment": target.word(),
            "wall": wall.to_string(),
            "project_proof": ProofBody::shown(project_proof),
            "wall_proof": ProofBody::shown(wall_proof),
            "acts": signed,
        }))
    }
}
