//! Writes a signed claim as its proof's JSON.

use crate::wire::proof::ProofBody;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use trigger::claim::{Custom, Received};

impl ProofBody {
    /// The signed form of a read, as a client sends it: the JSON of its proof, written by the one declaration the front parses it with.
    #[must_use]
    pub fn shown(received: &Received) -> Value {
        let claim = received.claim();
        let custom = match claim.custom() {
            Custom::Absent => None,
            Custom::Key(text) => Some(text.to_owned()),
        };
        json!(Self {
            id: claim.id().to_string(),
            origin: claim.origin().to_string(),
            agent: claim.agent().to_string(),
            action: claim.action().to_string(),
            key: received.proof().key().to_string(),
            signature: STANDARD.encode(received.proof().signature()),
            custom,
        })
    }
}
