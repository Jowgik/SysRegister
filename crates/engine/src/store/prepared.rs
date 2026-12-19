//! A statement ready to send.

use crate::bind::Param;
use crate::refusal::Refusal;
use sea_query::Value;

/// A statement ready to send: its text and its values, built by sea-query from an insert or a select and by nothing
/// else. It is made only by `insert`, `select` and `row`, so the store can be handed no update and no delete: a program
/// that passes one does not compile. A select is a `Selected`, which holds its typed statement beside it, so the columns and
/// the wall a select reads can be set; an insert holds none, and no read of a select's statement can be asked of it.
///
/// ```compile_fail,E0624
/// use engine::store::Prepared;
/// use sea_query::UpdateStatement;
/// fn refused(update: &UpdateStatement) {
///     let _never = Prepared::select(update);
/// }
/// ```
///
/// ```compile_fail,E0624
/// use engine::store::Prepared;
/// use sea_query::DeleteStatement;
/// fn refused(delete: &DeleteStatement) {
///     let _never = Prepared::select(delete);
/// }
/// ```
#[derive(Debug, Clone)]
pub struct Prepared {
    pub(super) sql: String,
    pub(super) params: Vec<Param>,
    pub(super) slots: Vec<(usize, [u8; 32])>,
}

impl Prepared {
    /// The most parameters one statement can carry. The Postgres protocol's Bind message states "the number of parameter
    /// values that follow" as an Int16, and the Parse message its parameter data types the same way (PostgreSQL 17,
    /// "Message Formats"), so a statement past 65,535 parameters cannot be sent; sqlx 0.8.6 refuses it as `Protocol`
    /// (`PgConnection::run`, `u16::try_from(arguments.len())`).
    pub const PARAMETERS: usize = 65_535;

    pub(super) fn of(sql: String, values: Vec<Value>) -> Result<Self, Refusal> {
        if values.len() > Self::PARAMETERS {
            return Err(Refusal::StatementTooWide);
        }
        let params = values.into_iter().map(Param::of).collect::<Result<Vec<Param>, Refusal>>()?;
        Ok(Self { sql, params, slots: Vec::new() })
    }

    /// How many values the statement carries.
    #[must_use]
    pub const fn values(&self) -> usize {
        self.params.len()
    }
}
