//! The length a fact's value is held to.

/// The most bytes a fact's text or bytes value holds: 1 MiB, written once for both.
pub(crate) const VALUE_BYTES: usize = 1_048_576;
