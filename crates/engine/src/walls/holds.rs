//! What one wall holds of one attribute.

/// What one wall of a database holds of one attribute, as `Walls::holding` reads it with no writer.
#[derive(Debug)]
pub enum Holds<T> {
    /// The wall's rows state the attribute: the first row read.
    Stated(T),
    /// The wall opens under its own key and states nothing of the attribute.
    Silent,
    /// The wall's founding act does not hold under its own key (the key destroyed, a founding row whose tag fails): its rows are
    /// not read.
    Unreadable,
}
