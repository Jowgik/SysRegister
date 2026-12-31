//! A verifier in the form the server reads.

use super::verifier::Verifier;
use base::limits::LOGIN_VERIFIER_ROUNDS;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

impl Verifier {
    /// The verifier in the one form the server reads (PostgreSQL 17, `pg_authid.rolpassword`).
    pub(super) fn text(&self) -> String {
        format!("SCRAM-SHA-256${LOGIN_VERIFIER_ROUNDS}:{}${}:{}", STANDARD.encode(self.salt), STANDARD.encode(self.stored), STANDARD.encode(self.server))
    }
}
