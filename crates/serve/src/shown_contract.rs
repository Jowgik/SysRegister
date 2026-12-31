//! The contract the front shows.

use crate::route;
use contract::wire;
use serde_json::{Value, json};

/// The routes and their shapes, versioned (bar 12), shown from the one route enum and the wire's own declarations.
pub(crate) fn contract() -> Value {
    json!({
        "version": contract::CONTRACT_VERSION,
        "deprecated": route::door::deprecated(),
        "routes": route::Route::shown_all(),
        "proof": wire::ProofBody::schema(),
    })
}
