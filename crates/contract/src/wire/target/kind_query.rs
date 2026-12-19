//! Reads the kind's name a query names.

use crate::refusal::Refusal;
use crate::wire::target::unescaping::unescaped;

/// The one query of the read of a kind's units: the kind's name.
pub const KIND: &str = "kind";

/// The kind's name a query of that one pair names.
pub(in crate::wire) fn kind_named(query: Option<&str>) -> Result<String, Refusal> {
    match query.and_then(|text| text.strip_prefix(KIND)).and_then(|rest| rest.strip_prefix('=')) {
        Some(named) => unescaped(named),
        None => Err(Refusal::KindUnnamed),
    }
}
