//! What a replay finds wrong with a kept ID token.

use base::id::Uuid;
use contract::refusal::Refusal;
use serde_json::{Value, json};

/// What is wrong with the ID token an act keeps.
#[derive(Debug)]
pub enum TokenFault {
    /// The platform wall keeps no key of the token's issuer under the id the act names.
    KeyMissing,
    /// The token is not opened, or not read, or does not hold under the key the act names: the check's own refusal.
    Unproven(Refusal),
}

/// One kept ID token that is not proven again, with its act.
#[derive(Debug)]
pub struct TokenFinding {
    pub(super) act: Uuid,
    pub(super) sequence: i64,
    pub(super) fault: TokenFault,
}

impl TokenFinding {
    /// The act's place in the wall's sequence.
    pub(crate) const fn sequence(&self) -> i64 {
        self.sequence
    }

    /// The finding as the replay's answer shows it, in the form of every finding there: the act, its place and the difference by its case. No
    /// token, subject or signature is in it.
    pub(crate) fn shown(&self) -> Value {
        let difference = match &self.fault {
            TokenFault::KeyMissing => json!({"case": "issuer_key_missing"}),
            TokenFault::Unproven(refusal) => json!({"case": "token_unproven", "code": refusal.code()}),
        };
        json!({"act": self.act.to_string(), "sequence": self.sequence, "difference": difference})
    }
}
