//! What a reader asks of one row read back.

use base::id::Uuid;
use base::refusal::Refusal;

/// One row read back, column by column, each as its kind: `C` is the row type's own column enum (`Stored::Column`), so a
/// column is named by its case and never by its text. A null where the column holds a value, or a value of another kind, is
/// a refusal, never a stand-in value.
pub trait Cells<C> {
    /// The id in `column`.
    ///
    /// # Errors
    /// A refusal when the column is absent, null or not an id of version 7.
    fn id(&self, column: &C) -> Result<Uuid, Refusal>;
    /// The time in `column`.
    ///
    /// # Errors
    /// A refusal when the column is absent, null or before 1970.
    fn time(&self, column: &C) -> Result<i64, Refusal>;
    /// The whole number in `column`.
    ///
    /// # Errors
    /// A refusal when the column is absent or null.
    fn int(&self, column: &C) -> Result<i64, Refusal>;
    /// The yes or no in `column`.
    ///
    /// # Errors
    /// A refusal when the column is absent or null.
    fn flag(&self, column: &C) -> Result<bool, Refusal>;
    /// The text in `column`.
    ///
    /// # Errors
    /// A refusal when the column is absent or null.
    fn text(&self, column: &C) -> Result<&str, Refusal>;
    /// The bytes in `column`.
    ///
    /// # Errors
    /// A refusal when the column is absent or null.
    fn bytes(&self, column: &C) -> Result<&[u8], Refusal>;
    /// The leaf in `column`.
    ///
    /// # Errors
    /// A refusal when the column is absent, null or not 32 bytes.
    fn leaf(&self, column: &C) -> Result<[u8; 32], Refusal>;
    /// The sixteen bytes in `column`, a fixed-width value that is no id (an id is read by `id`, which checks its version).
    ///
    /// # Errors
    /// A refusal when the column is absent or null; `StoredNotSixteenBytes` when it holds another length.
    fn sixteen_bytes(&self, column: &C) -> Result<[u8; 16], Refusal> {
        <[u8; 16]>::try_from(self.bytes(column)?).map_err(|_wrong_length| Refusal::StoredNotSixteenBytes)
    }
    /// The id in a column a row may leave absent: `None` only where the row stated it absent.
    ///
    /// # Errors
    /// A refusal when the column is missing or holds a value that is not an id of version 7.
    fn id_or_absent(&self, column: &C) -> Result<Option<Uuid>, Refusal>;
    /// The time in a column a row may leave absent: `None` only where the row stated it absent.
    ///
    /// # Errors
    /// A refusal when the column is missing or holds a time before 1970.
    fn time_or_absent(&self, column: &C) -> Result<Option<i64>, Refusal>;
    /// The whole number in a column a row may leave absent: `None` only where the row stated it absent.
    ///
    /// # Errors
    /// A refusal when the column is missing.
    fn int_or_absent(&self, column: &C) -> Result<Option<i64>, Refusal>;
    /// The yes or no in a column a row may leave absent: `None` only where the row stated it absent.
    ///
    /// # Errors
    /// A refusal when the column is missing.
    fn flag_or_absent(&self, column: &C) -> Result<Option<bool>, Refusal>;
    /// The text in a column a row may leave absent: `None` only where the row stated it absent.
    ///
    /// # Errors
    /// A refusal when the column is absent.
    fn text_or_absent(&self, column: &C) -> Result<Option<&str>, Refusal>;
    /// The bytes in a column a row may leave absent: `None` only where the row stated it absent.
    ///
    /// # Errors
    /// A refusal when the column is missing.
    fn bytes_or_absent(&self, column: &C) -> Result<Option<&[u8]>, Refusal>;
    /// The leaf in a column a row may leave absent: `None` only where the row stated it absent.
    ///
    /// # Errors
    /// A refusal when the column is missing or holds bytes that are not 32.
    fn leaf_or_absent(&self, column: &C) -> Result<Option<[u8; 32]>, Refusal>;
}
