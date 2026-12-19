//! What a transaction does with a row whose tag fails.

/// What a transaction does with a row whose tag fails (design.md E4 and section 11): it is never used either way. `Refuse` ends
/// the read with `RowTagFailed`; `Skip` reads on without the row: the writer that loads its memory has audited the wall first,
/// and the units the row touches are held out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Around {
    /// The read ends with `RowTagFailed`.
    Refuse,
    /// The row is left out.
    Skip,
}
