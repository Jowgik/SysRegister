//! The indexes of a kept table, declared once by its kind beside its columns (`Kept::lookups`) (founder, 2026-12-28: "indexing is
//! important, so build it now for all db."). An index is the columns it finds records by, an array of the kind's own column type, so an
//! index on a column the table does not have does not compile; the indexes of one table are a tuple of such arrays.
//!
//! A read by value names an index by its place in that tuple (`First::Index`, `Second::Index`), each place a type of its own, never columns, and gives one value for each of its
//! columns (`Served`). So a read no declared index serves does not compile, and every index declared is made with the table
//! (`kept::indexes`).

/// The place of the first index a kind declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum First {
    /// The index at this place.
    Index,
}

/// The place of the second index a kind declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Second {
    /// The index at this place.
    Index,
}

/// Every index of one kept table on columns `C`: none, one, or a pair, and nothing else, since no other type can implement it.
pub trait Lookups<C>: sealed::Declared<C> {}

impl<C, L: sealed::Declared<C>> Lookups<C> for L {}

/// Indexes with one at the place `P`, on `N` columns: what a read by value asks of its kind's indexes. No other crate can implement it,
/// so a read is served only by an index declared.
pub trait Served<P, C, const N: usize>: sealed::Placed<P, C, N> {}

impl<P, C, const N: usize, L: sealed::Placed<P, C, N>> Served<P, C, N> for L {}

/// The seal of `Lookups` and `Served`: what each reads of the declared indexes, implemented here for the tuples of arrays alone.
pub(super) mod sealed {
    use super::{First, Second};

    /// Indexes declared together.
    pub trait Declared<C> {
        /// The columns of each index, in the order declared.
        fn each(self) -> Vec<Vec<C>>;
    }

    /// Indexes with one at the place `P`.
    pub trait Placed<P, C, const N: usize> {
        /// The columns of the index at the place `at`, in the index's order.
        fn at(self, at: P) -> [C; N];
    }

    impl<C> Declared<C> for () {
        fn each(self) -> Vec<Vec<C>> {
            Vec::new()
        }
    }

    impl<C, const N: usize> Declared<C> for ([C; N],) {
        fn each(self) -> Vec<Vec<C>> {
            vec![Vec::from(self.0)]
        }
    }

    impl<C, const N: usize, const M: usize> Declared<C> for ([C; N], [C; M]) {
        fn each(self) -> Vec<Vec<C>> {
            vec![Vec::from(self.0), Vec::from(self.1)]
        }
    }

    impl<C, const N: usize> Placed<First, C, N> for ([C; N],) {
        fn at(self, _first: First) -> [C; N] {
            self.0
        }
    }

    impl<C, const N: usize, const M: usize> Placed<First, C, N> for ([C; N], [C; M]) {
        fn at(self, _first: First) -> [C; N] {
            self.0
        }
    }

    impl<C, const N: usize, const M: usize> Placed<Second, C, M> for ([C; N], [C; M]) {
        fn at(self, _second: Second) -> [C; M] {
            self.1
        }
    }
}
