//! A trigger as a row of the triggers table.


crate::schema!(Triggers = 21 => "triggers" => "The triggers table."; step Triggers = 5, Record, Compatible, "triggers", || Statement::Create(Box::new(tagged(<::trigger::Row as store::stored::Stored>::table()))));

use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored};
use crate::trigger::claim_cells::claim_cells;
use crate::trigger::names::{Column, Constraint};
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use record::start::Under;
use sea_query::{Expr, ExprTrait, Func, Iden, Index, Table, TableCreateStatement};
use trigger::Row;
use trigger::claim::{CUSTOM_LONGEST, Claim, Custom, Named, Received};
use trigger::refusal::Refusal;
use trigger::source::{By, Caused, SourceCase};

impl<M> crate::stored::Reaches for Row<'_, M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::Triggers, Column::Wall, Column::Id, crate::stored::Cover::Nothing, crate::stored::Keep::Nothing);
}

impl<M> Stored for Row<'_, M> {
    type Mark = M;
    type Column = Column;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    /// The triggers table as step 5 made it, without its time or its transaction; `add_time`, `add_transaction`, the
    /// constraints and `ask_once` are steps of their own. Its source case is edited in place before the first release
    /// (core-rules.md bar 12).
    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(Column::Table);
        let _columns = table
            .col(Kind::Id.column(Column::Wall))
            .col(Kind::Id.column(Column::Id))
            .col(Kind::Id.column(Column::Origin))
            .col(Kind::Id.column(Column::Agent))
            .col(Kind::Id.column(Column::Action))
            .col(Kind::Leaf.column(Column::Payload))
            .col(Kind::Text.absent_column(Column::CustomKey));
        for (column, kind) in Column::source() {
            let _source = table.col(kind.absent_column(column));
        }
        let _rest = table
            .col(Kind::Text.column(Column::Kind))
            .col(Kind::Int.column(Column::KindVersion))
            .col(Kind::Leaf.column(Column::Leaf))
            .col(Kind::Int.column(Column::SourceCase));
        let _key = table.primary_key(Index::create().name(Iden::to_string(&Constraint::Key)).col(Column::Wall).col(Column::Id));
        let _once = table.index(
            Index::create()
                .unique()
                .name(Iden::to_string(&Constraint::CustomKeyOncePerOrigin))
                .col(Column::Wall)
                .col(Column::Origin)
                .col(Column::CustomKey),
        );
        let _length = table.check((
            Constraint::CustomKeyLength,
            Expr::expr(Func::char_length(Expr::col(Column::CustomKey))).between(1, i32::from(CUSTOM_LONGEST)),
        ));
        let _source = table.check((Constraint::SourceOne, Column::one_shape()));
        table.to_owned()
    }

    fn columns() -> Vec<Column> {
        vec![
            Column::Wall,
            Column::Id,
            Column::Origin,
            Column::Agent,
            Column::Action,
            Column::Payload,
            Column::Time,
            Column::CustomKey,
            Column::ProofKey,
            Column::Proof,
            Column::CausedKind,
            Column::CausedVersion,
            Column::CausedTime,
            Column::CausedAct,
            Column::CausedNode,
            Column::Leaf,
            Column::Transaction,
            Column::Kind,
            Column::KindVersion,
            Column::SourceCase,
        ]
    }

    /// The values of the row, in the order of `columns`.
    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let mut cells = claim_cells(self.claim(), self.time()).to_vec();
        cells.extend(Column::source_cells(self.source())?);
        cells.extend([
            Cell::Leaf(self.stored_leaf()),
            Cell::Id(self.transaction()),
            Cell::Text(self.under().name().to_owned()),
            Cell::Int(self.under().version()),
            Cell::Int(self.source().number()),
        ]);
        Ok(cells)
    }
}

impl Lends for Row<'_> {}

impl Reads for Row<'_, Read> {
    fn read(cells: &dyn Cells<Column>) -> Result<Self, Refusal> {
        let (wall, id, origin) = (cells.id(&Column::Wall)?, cells.id(&Column::Id)?, cells.id(&Column::Origin)?);
        let (agent, action, payload) = (cells.id(&Column::Agent)?, cells.id(&Column::Action)?, cells.leaf(&Column::Payload)?);
        let (time, custom) = (cells.time(&Column::Time)?, Custom::stored(cells.text_or_absent(&Column::CustomKey)?));
        // Every source column is read, in the table's order (`Column::source()`), held or absent.
        let (proof_key, proof) = (cells.id_or_absent(&Column::ProofKey)?, cells.bytes_or_absent(&Column::Proof)?);
        let (caused_kind, caused_version) = (cells.text_or_absent(&Column::CausedKind)?, cells.int_or_absent(&Column::CausedVersion)?);
        let caused_time = cells.time_or_absent(&Column::CausedTime)?;
        let (caused_act, caused_node) = (cells.id_or_absent(&Column::CausedAct)?, cells.id_or_absent(&Column::CausedNode)?);
        let (leaf, transaction) = (cells.leaf(&Column::Leaf)?, cells.id(&Column::Transaction)?);
        let under = Under::of(cells.text(&Column::Kind)?, cells.int(&Column::KindVersion)?)?;
        let case = SourceCase::from_number(cells.int(&Column::SourceCase)?)?;
        // The row holds exactly the source columns its stored case holds (`Column::held`), each other absent.
        let held = Column::held(case.clone());
        let present = [proof_key.is_some(), proof.is_some(), caused_kind.is_some(), caused_version.is_some(), caused_time.is_some(), caused_act.is_some(), caused_node.is_some()];
        if !Column::source().iter().zip(present).all(|((column, _kind), stored)| held.contains(column) == stored) {
            return Err(Refusal::SourceNotOne);
        }
        let named = |name: Named| match name {
            Named::Wall => wall,
            Named::Id => id,
            Named::Agent => agent,
            Named::Action => action,
        };
        let by = match case {
            SourceCase::Signed => {
                let received = Received::restored(origin, named, payload, custom, proof_key.ok_or(Refusal::SourceNotOne)?, proof.ok_or(Refusal::SourceNotOne)?)?;
                return Self::stored(received, time, transaction, under, leaf);
            }
            SourceCase::Time => By::Time(caused_time.ok_or(Refusal::SourceNotOne)?),
            SourceCase::Act => By::Act(caused_act.ok_or(Refusal::SourceNotOne)?),
            SourceCase::TimeOn => By::TimeOn { due: caused_time.ok_or(Refusal::SourceNotOne)?, node: caused_node.ok_or(Refusal::SourceNotOne)? },
            SourceCase::ActOn => By::ActOn { act: caused_act.ok_or(Refusal::SourceNotOne)?, unit: caused_node.ok_or(Refusal::SourceNotOne)? },
        };
        // A cause's claim is the wall's own (`Claim::started`): a stored origin that is not the wall is its own refusal.
        let claim = Claim::started(named, payload, custom)?;
        if claim.origin() != origin {
            return Err(Refusal::CausedOriginNotWall);
        }
        let caused = Caused::new(caused_kind.ok_or(Refusal::SourceNotOne)?, caused_version.ok_or(Refusal::SourceNotOne)?, by)?;
        Self::stored_caused(claim, caused, time, transaction, under, leaf)
    }
}
