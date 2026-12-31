//! One stored command's row.

use store::stored::{Lends, Reads};
use base::mark::{Lent, Read};
use std::marker::PhantomData;
use crate::recorded::row::names::{CommandColumn, CommandConstraint};
use crate::refusal::Refusal;
use crate::store::Prepared;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use store::stored::{Cell, Cells, Kind, Stored};
use store::transaction::Column as TransactionColumn;
use crate::cause::Cause;
use crate::command::{Command, Sent};
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};
use transaction::Header;

/// One stored command: the wall, the transaction its act made and the command's bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandRow<M = Lent> {
    wall: Uuid,
    tx: Uuid,
    command: Vec<u8>,
    mark: PhantomData<M>,
}

impl CommandRow {
    /// The one way a command row is made (founder, 2026-12-17: "yes"): the row of `command`, its personal values sealed before it is written, so the stored command holds no plaintext
    /// (design.md section 10). The wall and the transaction are those of `header`, the transaction the command's act made.
    ///
    /// # Errors
    /// The refusal of `Command::encode_sealed`.
    pub fn of_sealed<M>(header: &Header<Cause, M>, command: &Command, wrap: &crate::keys::WrapKey, marks: &crate::command::bytes::Marks<'_>) -> Result<Self, Refusal> {
        Ok(Self { wall: header.wall(), tx: header.id(), command: command.encode_sealed(wrap, marks)?, mark: PhantomData })
    }

    /// The insert of the row.
    ///
    /// # Errors
    /// `StatementNoTable` or `StatementMismatch` from the statement's build.
    pub fn insert_prepared(&self) -> Result<Prepared, Refusal> {
        Prepared::row(self)
    }
}

impl<M> CommandRow<M> {
    /// The transaction the command's act made.
    #[must_use]
    pub const fn tx(&self) -> Uuid {
        self.tx
    }

    /// The command's stored bytes.
    #[must_use]
    pub fn stored(&self) -> &[u8] {
        &self.command
    }

    /// The command the bytes are of.
    ///
    /// # Errors
    /// The refusals of `Command::decode`.
    pub fn command(&self) -> Result<Command, Refusal> {
        Command::decode(&self.command)
    }

    /// The command the bytes are of, whole or written and not yet parsed.
    ///
    /// # Errors
    /// The refusals of `Sent::decode`.
    pub fn sent(&self) -> Result<Sent, Refusal> {
        Sent::decode(&self.command)
    }
}

impl<M> ::store::stored::Reaches for CommandRow<M> {
    const REACH: ::store::stored::Reach<Self::Column> =
        ::store::stored::Reach::of(::store::table::Table::Commands, CommandColumn::Wall, CommandColumn::Tx, ::store::stored::Cover::Leaf, ::store::stored::Keep::Nothing);
}

impl<M> Stored for CommandRow<M> {
    type Mark = M;
    type Column = CommandColumn;
    const SEALING: ::store::stored::Sealing<Self::Column> = ::store::stored::Sealing::Reached(<Self as ::store::stored::Reaches>::REACH);
    type Refusal = UnitRefusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(CommandColumn::Table);
        let _columns = table
            .col(Kind::Id.column(CommandColumn::Wall))
            .col(Kind::Id.column(CommandColumn::Tx))
            .col(Kind::Bytes.column(CommandColumn::Command));
        let _key = table.primary_key(Index::create().name(Iden::to_string(&CommandConstraint::Key)).col(CommandColumn::Wall).col(CommandColumn::Tx));
        let _reference = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&CommandConstraint::Transaction))
                .from(CommandColumn::Table, (CommandColumn::Wall, CommandColumn::Tx))
                .to(TransactionColumn::Table, (TransactionColumn::Wall, TransactionColumn::Id)),
        );
        table
    }

    fn columns() -> Vec<CommandColumn> {
        vec![CommandColumn::Wall, CommandColumn::Tx, CommandColumn::Command]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![Cell::Id(self.wall), Cell::Id(self.tx), Cell::Bytes(self.command.clone())])
    }
}

impl Lends for CommandRow {}

impl Reads for CommandRow<Read> {
    fn read(cells: &dyn Cells<CommandColumn>) -> Result<Self, UnitRefusal> {
        Ok(Self { wall: cells.id(&CommandColumn::Wall)?, tx: cells.id(&CommandColumn::Tx)?, command: cells.bytes(&CommandColumn::Command)?.to_vec(), mark: PhantomData })
    }
}
