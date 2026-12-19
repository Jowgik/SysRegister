//! Makes the hash the portal signs for a platform request.

use base::leaf::{Domain, Field};

/// The tag of a platform request's hash.
const PLATFORM_TAG: &str = "jowgik.front.platform.1";

/// The hash the portal signs for a platform request: its method, its path with its query, and its body's bytes.
///
/// # Errors
/// The abstract unit's refusal when the leaf cannot be made.
pub fn request_hash(method: &str, target: &str, body: &[u8]) -> Result<[u8; 32], base::refusal::Refusal> {
    Domain::Command.leaf(&[Field::Text(PLATFORM_TAG.into()), Field::Text(method.into()), Field::Text(target.into()), Field::Bytes(body.into())])
}
