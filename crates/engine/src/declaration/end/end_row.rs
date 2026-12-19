//! What an end row does, for every kind of declaration.

/// What an end row does, written once for every kind of declaration: `$row` is the end row of the declaration `$declared`,
/// made into the field `$made` of `Declarations`; its table is the store's (`store::declaration::end::stored!`). The row type itself is written out
/// at its kind, with the fields `wall`, `tx`, `line` and `ending`, so compile proof reads and seals it.
macro_rules! ended {
    ($row:ident, $declared:ty, $made:ident) => {
        impl $row {
            /// `Endable::end` of the kind: the end `made`'s transaction states at its next line of the declaration `ending`
            /// names, made of the row the engine read only when it stands and no unit uses it.
            fn made(
                made: &mut $crate::declaration::Declarations,
                ending: &$crate::declaration::end::Ending,
                declared: Option<&$declared>,
                ended: &::std::collections::BTreeMap<$crate::declaration::end::Ending, $row<::base::mark::Read>>,
                used: &[<$declared as $crate::declaration::end::Endable>::Used],
            ) -> Result<(), $crate::declaration::refusal::Refusal> {
                let row = ending.names(made.wall, declared, ended)?;
                // This transaction's own ends are keyed by the declaration each ends; an end it already made of the same declaration
                // is the same refusal as one read.
                if made.$made.contains_key(ending) {
                    return Err($crate::declaration::refusal::Refusal::DeclarationEnded);
                }
                if !used.is_empty() {
                    return Err(<$declared as $crate::declaration::end::Endable>::IN_USE);
                }
                let ending = $crate::declaration::end::Ending::of(row);
                let line = ::record::line::take(&mut made.end_line)?;
                let _first = made.$made.insert(ending.clone(), Self { wall: made.wall, tx: made.tx, line, ending, mark: ::std::marker::PhantomData });
                Ok(())
            }
        }

        impl<M> $row<M> {
            /// The row as the store holds it once written: a read row, never lent again.
            #[must_use]
            pub fn kept(&self) -> $row<::base::mark::Read> {
                $row { wall: self.wall, tx: self.tx, line: self.line, ending: self.ending.clone(), mark: ::std::marker::PhantomData }
            }

            /// The transaction that ended.
            #[must_use]
            pub const fn tx(&self) -> base::id::Uuid {
                self.tx
            }

            /// The line within the transaction.
            #[must_use]
            pub const fn line(&self) -> i64 {
                self.line
            }
        }

        impl $row<::base::mark::Read> {
            /// An end row read back from the store: its wall, its transaction, its line through the line's own parser, and
            /// the declaration it names. A read row is never one an act lends.
            ///
            /// # Errors
            /// The record unit's refusal when the line is below 1.
            pub fn stored(
                wall: base::id::Uuid,
                tx: base::id::Uuid,
                line: i64,
                ending: $crate::declaration::end::Ending,
            ) -> Result<Self, $crate::declaration::refusal::Refusal> {
                Ok(Self { wall, tx, line: ::record::line::parse(line)?, ending, mark: ::std::marker::PhantomData })
            }
        }

        impl<M> $crate::declaration::end::Ended for $row<M> {
            fn wall(&self) -> base::id::Uuid {
                self.wall
            }

            fn ends(&self) -> $crate::declaration::end::Ending {
                self.ending.clone()
            }
        }
    };
}

pub(crate) use ended;
