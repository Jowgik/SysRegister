//! The finding of the workspace's verifier for an algorithm.

use super::algorithm::Algorithm;
use contract::refusal::Refusal;
use rustls::pki_types::alg_id;
use rustls::pki_types::{AlgorithmIdentifier, SignatureVerificationAlgorithm};

impl Algorithm {
    /// The public key's and the signature's algorithm identifiers the verification algorithm is found by.
    const fn identifiers(&self) -> (AlgorithmIdentifier, AlgorithmIdentifier) {
        match self {
            Self::Rs256 => (alg_id::RSA_ENCRYPTION, alg_id::RSA_PKCS1_SHA256),
            Self::Es256 => (alg_id::ECDSA_P256, alg_id::ECDSA_SHA256),
            Self::EdDsa => (alg_id::ED25519, alg_id::ED25519),
        }
    }

    /// The workspace's verification algorithm for this algorithm.
    ///
    /// # Errors
    /// `TokenAlgorithmRefused` when the provider holds none.
    pub(super) fn verifier(&self) -> Result<&'static dyn SignatureVerificationAlgorithm, Refusal> {
        let (public, signature) = self.identifiers();
        for verifier in rustls_graviola::default_provider().signature_verification_algorithms.all {
            if verifier.public_key_alg_id() == public && verifier.signature_alg_id() == signature {
                return Ok(*verifier);
            }
        }
        Err(Refusal::TokenAlgorithmRefused)
    }
}
