//! A repeated refusal (founder-rulings.md#transaction, Decided 2026-11-14b, A and B: "two refusals are the same when they share
//! the agent, the operation called and the cause with no applied act of that agent between them; the first is recorded in full
//! and every repeat after it takes the minimum log (the limit is 1)"; "the minimum log is one row per repeat, written once,
//! tagged and sealed"). One row for each repeat: its wall, its trigger, the agent, its time and the first refusal's transaction
//! it repeats, with what the record needs of it and nothing more: the command whole, its personal values sealed (design.md
//! sections 9 and 10: the determinism check runs it again and must make this row again). The trigger's origin, custom key, action and ask hash are the signed claim's, read
//! from the command (a custom key stays used after a refusal, founder-rulings.md#transaction, answer 4), never copied into
//! columns of their own. It writes no transaction, no trigger, no action and no node.
//!
//! A repeat row is sealed by a block of its own, in its batch, under the batch's root (design.md section 6, step 9): the block
//! names the repeat's trigger where an act's block names its transaction (`sealing::Sealed`).

use store::stored::{Lends, Reads};
use base::mark::{Lent, Read};
use std::marker::PhantomData;
use crate::command::{Command, Sent};
use crate::keys::WrapKey;
use crate::refusal::Refusal;
use crate::store::Prepared;
use base::id::Uuid;
use base::refusal::Refusal as UnitRefusal;
use seal::row::Row as _;
use seal::table::Table as SealTable;
use sea_query::{ForeignKey, Iden, Index, Table, TableCreateStatement};
use store::stored::{Cell, Cells, Kind, Stored, shared};
use store::transaction::Column as TransactionColumn;

/// The names of the repeats table's columns.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RepeatColumn {
    /// The table itself.
    Table,
    /// The wall.
    Wall,
    /// The repeat's trigger: the id its origin signed.
    Trigger,
    /// The writer's time of the repeat.
    Time,
    /// The first refusal's transaction, the one the repeat repeats.
    First,
    /// The command, sealed as `Command::encode_sealed` gives it: no personal value in plain text.
    Command,
}

impl Iden for RepeatColumn {
    fn unquoted(&self) -> &str {
        match self {
            Self::Table => store::table::Table::Repeats.name(),
            Self::Wall => shared::WALL,
            Self::Trigger => "trigger_id",
            Self::Time => "time",
            Self::First => "first_tx",
            Self::Command => "command",
        }
    }
}

/// The names of the repeats table's keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepeatConstraint {
    /// One row for each trigger.
    Key,
    /// A repeat names a transaction of its wall.
    First,
}

impl Iden for RepeatConstraint {
    fn unquoted(&self) -> &str {
        match self {
            Self::Key => "repeats_key",
            Self::First => "repeats_first",
        }
    }
}

/// One repeated refusal as the store holds it. Made only from a proven trigger (`of`) or by reading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepeatRow<M = Lent> {
    wall: Uuid,
    trigger: Uuid,
    time: i64,
    first: Uuid,
    command: Vec<u8>,
    mark: PhantomData<M>,
}

impl RepeatRow {
    /// The repeat of the trigger `trigger` in the wall `wall`, proven at `time`, whose command `command` repeats the refusal
    /// recorded by the transaction `first`. The command is stored sealed, never plain: `wrap` is the wall's wrapping key and
    /// `sensitive` the attributes the kinds in force mark sensitive (design.md section 10).
    ///
    /// # Errors
    /// `TooLong` when a count or a length of the command does not fit its bytes; the key service's refusal of a value it cannot
    /// seal.
    pub fn of(wall: Uuid, trigger: Uuid, time: i64, first: Uuid, command: &Command, wrap: &WrapKey, marks: &crate::command::bytes::Marks<'_>) -> Result<Self, Refusal> {
        Ok(Self {
            wall,
            trigger,
            time,
            first,
            command: command.encode_sealed(wall, wrap, marks)?,
            mark: PhantomData,
        })
    }

    /// The insert of the row.
    ///
    /// # Errors
    /// `StatementNoTable` or `StatementMismatch` from the statement's build.
    pub fn insert_prepared(&self) -> Result<Prepared, Refusal> {
        Prepared::row(self)
    }
}

impl<M> RepeatRow<M> {
    /// The repeat's trigger.
    #[must_use]
    pub const fn trigger(&self) -> Uuid {
        self.trigger
    }

    /// The writer's time of the repeat.
    #[must_use]
    pub const fn time(&self) -> i64 {
        self.time
    }

    /// The first refusal's transaction.
    #[must_use]
    pub const fn first(&self) -> Uuid {
        self.first
    }

    /// The command's stored bytes.
    #[must_use]
    pub fn stored(&self) -> &[u8] {
        &self.command
    }

    /// The command the stored bytes are of.
    ///
    /// # Errors
    /// The refusals of `Command::decode`.
    pub fn command(&self) -> Result<Command, Refusal> {
        Command::decode(&self.command)
    }

    /// The command the stored bytes are of, whole or written and not yet parsed.
    ///
    /// # Errors
    /// The refusals of `Sent::decode`.
    pub fn sent(&self) -> Result<Sent, Refusal> {
        Sent::decode(&self.command)
    }

    /// The row's leaf: the one formula over the table and the row's cells (`seal::row::Row::leaf_in`).
    ///
    /// # Errors
    /// The seal's refusal of the hash.
    pub fn leaf(&self) -> Result<[u8; 32], Refusal> {
        self.leaf_in(SealTable::Repeats)
    }
}

impl<M> ::store::stored::Reaches for RepeatRow<M> {
    const REACH: ::store::stored::Reach<Self::Column> =
        ::store::stored::Reach::of(::store::table::Table::Repeats, RepeatColumn::Wall, RepeatColumn::Trigger, ::store::stored::Cover::Nothing, ::store::stored::Keep::Nothing);
}

impl<M> Stored for RepeatRow<M> {
    type Mark = M;
    type Column = RepeatColumn;
    const SEALING: ::store::stored::Sealing<Self::Column> = ::store::stored::Sealing::Reached(<Self as ::store::stored::Reaches>::REACH);
    type Refusal = UnitRefusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(RepeatColumn::Table);
        let _columns = table
            .col(Kind::Id.column(RepeatColumn::Wall))
            .col(Kind::Id.column(RepeatColumn::Trigger))
            .col(Kind::Time.column(RepeatColumn::Time))
            .col(Kind::Id.column(RepeatColumn::First))
            .col(Kind::Bytes.column(RepeatColumn::Command));
        let _key = table.primary_key(Index::create().name(Iden::to_string(&RepeatConstraint::Key)).col(RepeatColumn::Wall).col(RepeatColumn::Trigger));
        let _reference = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&RepeatConstraint::First))
                .from(RepeatColumn::Table, (RepeatColumn::Wall, RepeatColumn::First))
                .to(TransactionColumn::Table, (TransactionColumn::Wall, TransactionColumn::Id)),
        );
        table.to_owned()
    }

    fn columns() -> Vec<RepeatColumn> {
        vec![
            RepeatColumn::Wall,
            RepeatColumn::Trigger,
            RepeatColumn::Time,
            RepeatColumn::First,
            RepeatColumn::Command,
        ]
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        Ok(vec![
            Cell::Id(self.wall),
            Cell::Id(self.trigger),
            Cell::Time(self.time),
            Cell::Id(self.first),
            Cell::Bytes(self.command.clone()),
        ])
    }
}

impl Lends for RepeatRow {}

impl Reads for RepeatRow<Read> {
    fn read(cells: &dyn Cells<RepeatColumn>) -> Result<Self, UnitRefusal> {
        Ok(Self {
            wall: cells.id(&RepeatColumn::Wall)?,
            trigger: cells.id(&RepeatColumn::Trigger)?,
            time: cells.time(&RepeatColumn::Time)?,
            first: cells.id(&RepeatColumn::First)?,
            command: cells.bytes(&RepeatColumn::Command)?.to_vec(),
            mark: PhantomData,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{ActFact, Command};
    use crate::keys::empty;
    use base::fact::FactValue;
    use base::id::issue;
    use std::collections::BTreeSet;
    use trigger::claim::{Custom, Received};

    /// A command of `wall` whose trigger states `attribute` as `secret name`, under a received trigger (no key signs it here).
    fn command(wall: Uuid, attribute: Uuid) -> Result<Command, String> {
        let received = Received::restored(wall, move |_named| wall, [0_u8; 32], Custom::claimed(issue()), issue(), &[0_u8; 64]).map_err(|refused| format!("{refused:?}"))?;
        let value = FactValue::text("secret name").map_err(|refused| format!("{refused:?}"))?;
        let command = Command::new(received, String::from("a repeat"), Vec::new()).map_err(|refused| format!("{refused:?}"))?;
        Ok(command.trigger_stating(ActFact::new(attribute, value)))
    }

    /// The repeat's row holds no plain text of a sensitive value, and its command reads back as the same transaction and the same
    /// trigger claim (design.md section 10; section 9's determinism check needs the command again).
    #[test]
    fn a_repeats_command_is_stored_sealed_and_reads_back_as_the_same_claim() -> Result<(), String> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|refused| format!("{refused}"))?;
        runtime.block_on(async {
            let wall = issue();
            let (trigger, first, attribute) = (issue(), issue(), issue());
            let command = command(wall, attribute)?;
            let keys = empty();
            let _key = keys.found(wall).await.map_err(|refused| format!("{refused:?}"))?;
            let wrap = keys.wrap_key(wall).await.map_err(|refused| format!("{refused:?}"))?;
            let sensitive = BTreeSet::from([attribute]);
            let row = RepeatRow::of(wall, trigger, 1, first, &command, &wrap, &crate::command::bytes::Marks::stating(sensitive, &crate::kind_rules::kinds::WallKinds::of(wall))).map_err(|refused| format!("{refused:?}"))?;
            let stored = row.stored();
            if stored.windows(b"secret name".len()).any(|window| window == b"secret name") {
                return Err(String::from("the repeat's bytes hold the sensitive value in plain text"));
            }
            let decoded = row.command().map_err(|refused| format!("{refused:?}"))?;
            if decoded.transaction() != command.transaction() {
                return Err(String::from("the decoded command names another transaction"));
            }
            let before = command.signed().map_err(|refused| format!("{refused:?}"))?;
            let after = decoded.signed().map_err(|refused| format!("{refused:?}"))?;
            if before.claim() != after.claim() {
                return Err(String::from("the decoded command does not keep the trigger's claim"));
            }
            Ok(())
        })
    }
}
