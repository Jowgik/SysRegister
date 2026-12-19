//! Is the environment a founding request names.

use crate::wire::environment::Environment;

/// The environment a founding request names (ADR 0005 section 3): a contract 13 body names the one its wall was issued in; a contract 12
/// body names none, its own case, and no environment is taken in its place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Named {
    /// The environment the wall was issued in, as the body names it.
    Issued(Environment),
    /// A contract 12 body: it names no environment.
    Unnamed,
}
