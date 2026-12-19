//! Makes the hash the portal signs for a second factor.

use crate::wire::factor::Factor;
use base::id::Uuid;
use base::leaf::{Domain, Field};

impl Factor {
    /// The hash the portal signs for a second factor passed at `at` for an act on `wall`.
    ///
    /// # Errors
    /// The abstract unit's refusal when the leaf cannot be made.
    pub fn hash(wall: Uuid, at: i64) -> Result<[u8; 32], base::refusal::Refusal> {
        Domain::Command.leaf(&[Field::Text(FACTOR_TAG.into()), Field::Id(wall), Field::Int(at)])
    }
}

/// The tag of a second factor's hash.
const FACTOR_TAG: &str = "jowgik.front.factor.1";
