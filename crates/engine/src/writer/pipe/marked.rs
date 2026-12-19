//! Whether the references of a batch's sheet are read.

use crate::sheet::marks::Marks;

/// The references of a batch in flight's sheet: read once, when a later batch first asks for them, or not read yet.
#[derive(Debug)]
pub enum Marked {
    /// Not read yet.
    Unread,
    /// Read.
    Read(Marks),
}
