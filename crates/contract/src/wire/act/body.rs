//! Is the body of an act, in either form.

use crate::wire::factor::body::FactorBody;
use crate::wire::field::Kind;
use crate::wire::proof::ProofBody;
use crate::wire_types;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

wire_types! {
    /// An act in the old form: the engine's stored bytes of a signed command, base64 in JSON, and the second factor a live key's act
    /// carries.
    CommandActBody {
        command: String => Kind::Base64("the signed command's stored bytes"),
        #[serde(skip_serializing_if = "Option::is_none")]
        second_factor: Option<FactorBody> => Kind::Optional(FactorBody::schema),
    }

    /// An act in the developer's own form (ADR 0004, ADR 0005 section 5): the body's exact text, which the proof signs the hash of, as
    /// sent, and the second factor a live key's act carries.
    BodyActBody {
        body: String => Kind::Text("the act's JSON body, exactly as signed"),
        hash: String => Kind::Base64("the 32 bytes the claim signs: the hash of the body's exact bytes"),
        proof: ProofBody => Kind::Object(ProofBody::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        second_factor: Option<FactorBody> => Kind::Optional(FactorBody::schema),
    }
}

/// The body of `POST /v1/walls/{wall}/acts`: an act in the old form or in the developer's own. The wire names one of the two by the
/// fields it sends: `command`, or `body` with its `proof`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ActBody {
    /// The engine's stored bytes of a signed command.
    Command(CommandActBody),
    /// The developer's signed JSON body.
    Body(BodyActBody),
}

impl ActBody {
    /// The body as the contract shows it: each form with its fields.
    #[must_use]
    pub fn schema() -> Value {
        json!({"one_of": [CommandActBody::schema(), BodyActBody::schema()]})
    }
}
