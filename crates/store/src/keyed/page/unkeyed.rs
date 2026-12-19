//! Why a page cannot be asked for.

/// Why a page cannot be asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unkeyed {
    /// A page of no rows.
    SizeNone,
    /// An order by bytes or a decimal.
    OrderNotKeyed,
    /// A cursor that stands on a value where the page has no order.
    CursorWithoutOrder,
    /// A cursor whose value is not of the ordered fact's key.
    CursorValueWrong,
}
