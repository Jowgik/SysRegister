//! Is the body that asks for a wall.

use crate::wire::field::Kind;
use crate::wire_types;

wire_types! {
    /// The body of `POST /v1/walls`: the environment the wall belongs to.
    FoundationBody {
        environment: String => Kind::Text("an environment's name: sandbox or live"),
    }
}
