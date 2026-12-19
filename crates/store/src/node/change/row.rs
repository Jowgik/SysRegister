//! A membership change as a row of the memberships table.


crate::schema!(Memberships = 10 => "memberships" => "The memberships table: the membership changes of the transactions, with the columns that name each member by the table of its atom."; step Memberships = 20, Record, Compatible, "memberships", || Statement::Create(Box::new(tagged(<Change>::table()))));

use crate::node;
use crate::node::change::names::{Column, Constraint};
use crate::stored::{Cell, Cells, Kind, Lends, Reads, Stored, from_first};
use crate::transaction::Column as TransactionColumn;
use ::node::change::{Change, Numbered, Step};
use ::node::member::{Atom, Member};
use ::node::refusal::Refusal;
use base::mark::Read;
use base::refusal::Refusal as UnitRefusal;
use sea_query::{Expr, ExprTrait, ForeignKey, Iden, Index, Table, TableCreateStatement};

impl<M> crate::stored::Reaches for Change<M> {
    const REACH: crate::stored::Reach<Self::Column> =
        crate::stored::Reach::of(crate::table::Table::Memberships, Column::Wall, Column::Transaction, crate::stored::Cover::Nothing, crate::stored::Keep::Nothing);
}

impl<M> Stored for Change<M> {
    type Mark = M;
    type Column = Column;
    const SEALING: crate::stored::Sealing<Self::Column> = crate::stored::Sealing::Reached(<Self as crate::stored::Reaches>::REACH);
    type Refusal = Refusal;

    fn table() -> TableCreateStatement {
        let mut table = Table::create();
        let _named = table.table(Column::Table);
        let _columns = table
            .col(Kind::Id.column(Column::Wall))
            .col(Kind::Id.column(Column::Transaction))
            .col(Kind::Int.column(Column::Line))
            .col(Kind::Id.column(Column::Node));
        for atom in Atom::each() {
            let _member = table.col(Kind::Id.absent_column(Column::Reference(atom)));
        }
        let _rest = table
            .col(Kind::Int.column(Column::Step))
            .col(Kind::Int.column(Column::Sequence))
            .col(Kind::Int.column(Column::Place))
            .col(Kind::Int.column(Column::CountAfter))
            .col(Kind::Leaf.column(Column::Leaf));
        let _key = table.primary_key(
            Index::create().name(Iden::to_string(&Constraint::Key)).col(Column::Wall).col(Column::Transaction).col(Column::Line),
        );
        let _placed = table
            .index(Index::create().name(Iden::to_string(&Constraint::Placed)).unique().col(Column::Wall).col(Column::Node).col(Column::Place));
        for atom in Atom::each() {
            let _sequenced = table.index(
                Index::create()
                    .name(Iden::to_string(&Constraint::Sequenced(atom.clone())))
                    .unique()
                    .col(Column::Wall)
                    .col(Column::Node)
                    .col(Column::Reference(atom.clone()))
                    .col(Column::Sequence),
            );
            let _once = table.index(
                Index::create()
                    .name(Iden::to_string(&Constraint::Once(atom.clone())))
                    .unique()
                    .col(Column::Wall)
                    .col(Column::Transaction)
                    .col(Column::Node)
                    .col(Column::Reference(atom)),
            );
        }
        let _transaction = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Transaction))
                .from(Column::Table, (Column::Wall, Column::Transaction))
                .to(TransactionColumn::Table, (TransactionColumn::Wall, TransactionColumn::Id)),
        );
        let _node = table.foreign_key(
            ForeignKey::create()
                .name(Iden::to_string(&Constraint::Node))
                .from(Column::Table, (Column::Wall, Column::Node))
                .to(node::Column::Table, (node::Column::Wall, node::Column::Id)),
        );
        let _from_one = table.check((Constraint::LineFromOne, from_first(Column::Line, record::line::FIRST)));
        let _sequence = table.check((Constraint::SequenceFromOne, from_first(Column::Sequence, record::line::FIRST)));
        let _place = table.check((Constraint::PlaceFromOne, from_first(Column::Place, record::line::FIRST)));
        let _count = table.check((Constraint::CountNotBelowZero, Expr::col(Column::CountAfter).gte(0)));
        let set = Atom::each().fold(Expr::val(0_i64), |sum, atom| {
            sum.add(Expr::case(Expr::col(Column::Reference(atom)).is_not_null(), 1_i64).finally(0_i64))
        });
        let _one = table.check((Constraint::OneMember, set.eq(1_i64)));
        table.to_owned()
    }

    fn columns() -> Vec<Column> {
        let mut columns = vec![Column::Wall, Column::Transaction, Column::Line, Column::Node];
        columns.extend(Atom::each().map(Column::Reference));
        columns.extend([Column::Step, Column::Sequence, Column::Place, Column::CountAfter, Column::Leaf]);
        columns
    }

    fn cells(&self) -> Result<Vec<Cell>, UnitRefusal> {
        let member = self.member();
        let mut cells = vec![Cell::Id(self.wall()), Cell::Id(self.transaction()), Cell::Int(self.line()), Cell::Id(self.node())];
        for atom in Atom::each() {
            cells.push(if member.atom() == atom { Cell::Id(member.id()) } else { Cell::Absent(Kind::Id) });
        }
        cells.extend([
            Cell::Int(self.step().number()),
            Cell::Int(self.sequence()),
            Cell::Int(self.place()),
            Cell::Int(self.count_after()),
            Cell::Leaf(self.leaf()),
        ]);
        Ok(cells)
    }
}

impl Lends for Change {}

impl Reads for Change<Read> {
    fn read(cells: &dyn Cells<Column>) -> Result<Self, Refusal> {
        let (wall, transaction, line, node) = (cells.id(&Column::Wall)?, cells.id(&Column::Transaction)?, cells.int(&Column::Line)?, cells.id(&Column::Node)?);
        let mut named = Vec::with_capacity(1);
        for atom in Atom::each() {
            if let Some(id) = cells.id_or_absent(&Column::Reference(atom.clone()))? {
                named.push(Member::of(atom, id));
            }
        }
        let (Some(member), None) = (named.first().cloned(), named.get(1)) else {
            return Err(Refusal::MemberColumnsNotOne);
        };
        let numbered = Numbered::of(
            member,
            node,
            Step::from_number(cells.int(&Column::Step)?)?,
            cells.int(&Column::Sequence)?,
            cells.int(&Column::Place)?,
            cells.int(&Column::CountAfter)?,
        );
        Self::stored(wall, transaction, line, numbered, cells.leaf(&Column::Leaf)?)
    }
}
