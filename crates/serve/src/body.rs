//! The longest body of a request.

/// The longest body the front reads, in bytes (`base::limits`): what its listener reads a body up to (`serve::listen`).
pub const BODY_LONGEST: usize = base::limits::FRONT_BODY_BYTES;
