//! One end of a declaration a command makes.

use crate::declaration::end::Ending;

/// One end a command makes: the declaration `Ending` names, of the kind the case says. A new row names it and nothing is
/// changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    /// A fact declaration ended.
    Fact(Ending),
    /// A measure declaration ended.
    Measure(Ending),
}
