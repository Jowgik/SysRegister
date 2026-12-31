//! The bytes that are signed: the one function that writes the message a signature is made over and checked over. A message that is a
//! leaf (a claim's) is the leaf's own 32 bytes, written by `Domain::leaf`.

/// The message of `parts`: each part's own bytes in the order given, with nothing put before, between or after them. A format whose
/// parts are held apart by a mark (Standard Webhooks, a JSON Web Signature) gives the mark as a part.
#[must_use]
pub fn message(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}
