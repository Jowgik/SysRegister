//! Where a member of each atom is stored: the table of the atom and the columns that name a member's wall and id.

use crate::action::Column as ActionColumn;
use crate::node::Column as NodeColumn;
use crate::node::change::{Column as MembershipColumn, Constraint};
use crate::record::start::StartColumn;
use crate::transaction::Column as TransactionColumn;
use crate::trigger::Column as TriggerColumn;
use node::member::Atom;
use sea_query::{Iden, TableForeignKey};

impl Constraint {
    /// The reference named `Member(atom)` that holds a membership's member of `atom` to its row: from the membership's wall and
    /// its member column of that atom to the table of the atom, its wall and its id, each the atom's own column. A member of
    /// another atom leaves the column absent, which the reference does not hold.
    #[must_use]
    pub fn member(atom: &Atom) -> TableForeignKey {
        let mut held = TableForeignKey::new();
        let _named = held.name(Iden::to_string(&Self::Member(atom.clone()))).from_tbl(MembershipColumn::Table).from_col(MembershipColumn::Wall).from_col(MembershipColumn::Reference(atom.clone()));
        let _to = match atom {
            Atom::Record => held.to_tbl(StartColumn::Table).to_col(StartColumn::Wall).to_col(StartColumn::Unit),
            Atom::Trigger => held.to_tbl(TriggerColumn::Table).to_col(TriggerColumn::Wall).to_col(TriggerColumn::Id),
            Atom::Action => held.to_tbl(ActionColumn::Table).to_col(ActionColumn::Wall).to_col(ActionColumn::Id),
            Atom::Transaction => held.to_tbl(TransactionColumn::Table).to_col(TransactionColumn::Wall).to_col(TransactionColumn::Id),
            Atom::Node => held.to_tbl(NodeColumn::Table).to_col(NodeColumn::Wall).to_col(NodeColumn::Id),
        };
        held
    }
}
