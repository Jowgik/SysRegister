//! What a call of the deploy route sends on the wire.

use contract::wire::{Kind, ProofBody};
use contract::wire_types;

wire_types! {
    /// One act of a deploy, signed by the developer's key of the wall it is for.
    DeployAct {
        wall: String => Kind::Id,
        command: String => Kind::Base64("the signed command's stored bytes"),
    }

    /// `POST /v1/walls/{wall}/deploy`: the project is the path's wall.
    DeployBody {
        definitions: String => Kind::Text("the definitions file's text"),
        environment: String => Kind::Text("the environment to move: sandbox or production"),
        wall: String => Kind::Id,
        project_proof: ProofBody => Kind::Object(ProofBody::schema),
        wall_proof: ProofBody => Kind::Object(ProofBody::schema),
        acts: Vec<DeployAct> => Kind::List(DeployAct::schema),
        ends_kinds: Option<bool> => Kind::OptionalFlag("true when the caller signs the deprecate and keep steps; left out or false, no such step is asked and the answer's left_out names the kinds"),
        reason: Option<String> => Kind::OptionalText("why the developer deploys, which every step is signed with; null or left out by a caller written before it was asked, whose acts record that no reason was stated"),
    }
}
