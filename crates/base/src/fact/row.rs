//! What a row of an atom's facts table does.

/// What a row of an atom's facts table does, written once for the trigger, the action and the transaction: `$row` is the
/// row and `$holder` names the atom it belongs to. The row type itself is written out at its atom, with the fields `wall`,
/// `holder`, `fact` and `mark` (lent or read, `crate::mark`), so compile proof reads and seals it; its table is the store's
/// (`store::held`).
#[macro_export]
macro_rules! held {
    ($row:ident, $holder:ident) => {
        impl<'a> $row<'a> {
            /// The fact of the atom `holder` in `wall`, as its row: made only by its atom (`fact_rows`), lending the fact the
            /// atom holds.
            pub(crate) const fn of(wall: $crate::id::Uuid, holder: $crate::id::Uuid, fact: &'a $crate::fact::Fact) -> Self {
                Self { wall, holder, fact: ::std::borrow::Cow::Borrowed(fact), mark: ::std::marker::PhantomData }
            }
        }

        impl<M> $row<'_, M> {
            /// The wall.
            #[must_use]
            pub const fn wall(&self) -> $crate::id::Uuid {
                self.wall
            }

            /// The atom the row belongs to: what the engine groups rows by.
            #[must_use]
            pub const fn $holder(&self) -> $crate::id::Uuid {
                self.holder
            }

            /// The fact the row holds.
            #[must_use]
            pub fn into_fact(self) -> $crate::fact::Fact {
                self.fact.into_owned()
            }

            /// The fact the row holds, borrowed: what the store writes.
            #[must_use]
            pub fn fact(&self) -> &$crate::fact::Fact {
                &self.fact
            }

            /// The row as the store holds it once written: a read row, never lent again.
            #[must_use]
            pub fn kept(&self) -> $row<'static, $crate::mark::Read> {
                $row { wall: self.wall, holder: self.holder, fact: ::std::borrow::Cow::Owned(self.fact.clone().into_owned()), mark: ::std::marker::PhantomData }
            }
        }

        impl $row<'_, $crate::mark::Read> {
            /// A row read back from the store: its wall, its atom and its fact, each already through its own parser. A read
            /// row is never one its atom lends: the store never writes it.
            #[must_use]
            pub const fn stored(wall: $crate::id::Uuid, holder: $crate::id::Uuid, fact: $crate::fact::Fact) -> Self {
                Self { wall, holder, fact: ::std::borrow::Cow::Owned(fact), mark: ::std::marker::PhantomData }
            }
        }
    };
}
