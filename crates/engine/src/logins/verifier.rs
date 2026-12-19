//! What the server keeps of a password.

/// The rounds of a verifier, PostgreSQL's own default (`scram_iterations`).
pub(super) const ROUNDS: u32 = 4_096;

/// What the server keeps of a password, from which the password is not read back (RFC 5802, section 3).
#[derive(Clone, PartialEq, Eq)]
pub struct Verifier {
    pub(super) salt: [u8; 16],
    pub(super) stored: [u8; 32],
    pub(super) server: [u8; 32],
}

impl std::fmt::Debug for Verifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Verifier(redacted)")
    }
}
