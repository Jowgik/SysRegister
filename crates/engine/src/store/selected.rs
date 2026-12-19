//! A select ready to send.

use super::prepared::Prepared;
use sea_query::SelectStatement;

/// A select ready to send: the statement prepared and the typed statement it was built from, the one door to setting what a
/// select reads (`Selected::with_tag_of`, `Selected::of_wall`).
#[derive(Debug, Clone)]
pub struct Selected {
    pub(super) prepared: Prepared,
    pub(super) statement: SelectStatement,
}
