//! Whether a row is one its atom lends to the store or one read back from it (founder, 2026-11-14: "FIX THEM", break 7): every
//! row type of a table carries one of these two marks as a type parameter, lent by default. The store writes only a lent row
//! (`store::stored::Lends`) and reads back only a read row (`store::stored::Reads`), so raw parts or a forged read never become a
//! row the store writes: a read row has no insert, and no function turns one into a lent row. A row carries its mark in its
//! type only (`PhantomData`), so what holds a row's mark is the row type's constructor, never the mark: the one case of each
//! mark is public and anyone can make it, and a value of it carries nothing, since no row and no function takes one. The mark
//! is an enum of one case because the compile-proof generator refuses an enum with none and a struct with no field (it is
//! made by anyone just the same), and ban 17 refuses a struct of one private field.

/// A row its atom lends to the store: made by the atom's own function from what it holds, the only row the store writes. Its
/// one case makes no row; only the row type's own constructor does.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Lent {
    /// Lent by its atom: a value anyone can make, which makes no row.
    ByItsAtom,
}

/// A row read back from the store: its fields through their own parsers, never written again. Its one case makes no row; only
/// the store's read (`store::stored::Reads`) does.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Read {
    /// Read back from the store: a value anyone can make, which makes no row.
    FromTheStore,
}
