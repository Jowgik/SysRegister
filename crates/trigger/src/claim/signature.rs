//! What an early check of a signature gave.

use crate::refusal::Refusal;

/// Whether a claim's signature was checked before the writer holds it to its keys: not yet, or under the key of these bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signature {
    /// The signature is checked when the claim is verified.
    Unchecked,
    /// The signature was checked under the key of these bytes (`Received::checked`).
    CheckedUnder([u8; 32]),
    /// The signature was refused under the key of these bytes, with this refusal (`Received::checked`): it stands when the
    /// writer's key is the same key, at the signature's step.
    RefusedUnder([u8; 32], Refusal),
    /// The keys the claim arrived under hold no key its proof names, with their refusal (`KeyUnknown`, `KeyOfAnotherOrigin`):
    /// the writer's own key step (`Received::key`) decides under its later keys, the step this refusal was met at.
    Unkeyed(Refusal),
}
