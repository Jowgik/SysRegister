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
    }
}
