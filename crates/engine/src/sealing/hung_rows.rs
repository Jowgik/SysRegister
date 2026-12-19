//! The one list of the row types that hang on a key of a commit.

use super::covered::Covered;
use super::hangs::Hangs;
use super::reached::Reached;
use crate::declaration::end::Declared;
use crate::declaration::fact::{FactDeclarationRow, FactEndRow};
use crate::declaration::measure::{MeasureEndRow, MeasureRow};
use crate::recorded::row::CommandRow;
use crate::repeat::RepeatRow;
use base::id::Uuid;
use base::mark::Read;
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use record::value::HoldingRow;
use transaction::Header;
use transaction::path::Row;
use trigger::key::{KeyEndRow, KeyRow};

/// `$reached` is what a commit reaches the rows by and `$carried` the row's own accessor of the key its reach names, written side
/// by side once; the table, the wall and the key column are the row type's own reach (`Reaches::REACH`).
macro_rules! hangs {
    ($row:ty, $reached:ident, $carried:ident) => {
        impl Hangs for $row {
            const REACHED: Reached = Reached::$reached;

            fn carried(&self) -> Uuid {
                self.$carried()
            }
        }
    };
}

/// The covered row types, each once with what a commit reaches it by and its accessor of that key: each is made `Covered`, and
/// `each_covered!` is made from the same list, so `$each!` is called with each row type the list names and no second list exists.
/// `$d` is the `$` token, passed in so the macro made here can name its own argument.
macro_rules! covering {
    ($d:tt $(($row:ty, $reached:ident, $carried:ident)),+ $(,)?) => {
        $(
            hangs!($row, $reached, $carried);
            impl Covered for $row {}
        )+

        /// Every covered row type, once: `$each!` is called with each.
        macro_rules! each_covered {
            ($d each:ident) => {
                $( $d each!($row); )+
            };
        }
    };
}

/// The row types that hang on a key and are not covered, each once: each is made `Hangs`, and `each_uncovered!` is made from the
/// same list. `$d` is the `$` token, as in `covering!`.
macro_rules! hanging {
    ($d:tt $(($row:ty, $reached:ident, $carried:ident)),+ $(,)?) => {
        $( hangs!($row, $reached, $carried); )+

        /// Every hung row type the seal does not cover, once: `$each!` is called with each.
        macro_rules! each_uncovered {
            ($d each:ident) => {
                $( $d each!($row); )+
            };
        }
    };
}

hanging!($
    (Header<crate::cause::Cause, Read>, Transaction, id),
    (trigger::Row<'static, Read>, Trigger, id),
    (Row<'static, Read>, Transaction, transaction),
    (VersionRow<Read>, Transaction, tx),
    (FactRow<Read>, Transaction, tx),
    (HoldingRow<Read>, Transaction, tx),
    (node::Header<Read>, Node, id),
    (action::Row<Read>, Transaction, transaction),
    (node::change::Change<Read>, Transaction, transaction),
    (RepeatRow<Read>, Repeat, trigger),
);
covering!($
    (transaction::fact::Row<'static, Read>, Transaction, transaction),
    (trigger::fact::Row<'static, Read>, Trigger, trigger),
    (action::fact::Row<'static, Read>, Action, action),
    (node::VersionRow<Read>, Transaction, tx),
    (node::FactRow<Read>, Transaction, tx),
    (node::Current<Read>, Transaction, tx),
    (FactDeclarationRow<Read>, Transaction, tx),
    (FactEndRow<Read>, Transaction, tx),
    (MeasureRow<Read>, Transaction, tx),
    (MeasureEndRow<Read>, Transaction, tx),
    (KeyRow<Read>, Transaction, tx),
    (KeyEndRow<Read>, Transaction, tx),
    (Start<Read>, Transaction, tx),
    (action::node::Row<crate::cause::Cause, Read>, Transaction, transaction),
    (crate::grant::Row<Read>, Node, node),
    (CommandRow<Read>, Transaction, tx),
);
