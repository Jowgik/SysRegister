//! Reads the files a check names.

use crate::Failure;
use crate::verify::refused::sealed;
use contract::anchored::HeadAnswer;
use contract::wire;
use engine::kind_rules::declaring::VerifyingKey;
use seal::publish::Published;

/// The file at `path`, read whole.
///
/// # Errors
/// `VerifyFileUnread` when it cannot be read.
pub(super) fn file(path: &str) -> Result<Vec<u8>, Failure> {
    std::fs::read(path).map_err(|_unread| Failure::VerifyFileUnread)
}

/// The sealer's public key the file at `path` holds: its 32 bytes.
///
/// # Errors
/// `VerifyFileUnread`; the seal's `SealerKeyNotValid` for bytes that are no Ed25519 public key.
pub(super) fn sealer(path: &str) -> Result<VerifyingKey, Failure> {
    seal::head::sealer_key(&file(path)?).map_err(sealed)
}

/// The head the file at `path` holds, once its signature is the sealer's `key`'s over its wall, number and head.
///
/// # Errors
/// `VerifyFileUnread`; the wire's refusal of a file that is not the head's JSON; the refusals of `HeadAnswer::signed`; the seal's
/// `HeadSignatureRefused` when the signature is not the sealer's.
pub(super) fn published(key: &VerifyingKey, path: &str) -> Result<Published, Failure> {
    let answer: HeadAnswer = wire::json(&file(path)?).map_err(Failure::refused)?;
    answer.signed().map_err(Failure::refused)?.published(key).map_err(sealed)
}
