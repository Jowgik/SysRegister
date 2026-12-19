//! A join or a leave on the wire.

use crate::body::member::MemberBody;
use serde::Deserialize;

/// A join or a leave: a member and the node it joins or leaves.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkBody {
    pub(super) member: MemberBody,
    pub(super) node: String,
}
