//! Builds the statement of a step.

use crate::declaration::fact::Lined;
use crate::keyed::page::asked::Page;
use crate::keyed::page::reach::Reach;
use crate::keyed::page::step::Step;
use crate::keyed::page::value_test::Test;
use crate::record::fact::FactColumn;
use crate::record::start::StartColumn;
use crate::stored::{Cell, Stored};
use crate::wall;
use base::id::Uuid;
use base::mark::Read;
use record::fact::Stance;
use record::start::Start;
use sea_query::{Expr, ExprTrait, IntoIden, Order, Query, SelectStatement, SimpleExpr};

impl Page {
    /// The statement of `step`, reading at most `wanted` rows: the columns of the units' own rows, so the engine reads each as
    /// a `Start`, its tag checked.
    #[must_use]
    pub fn select(&self, step: &Step, wanted: u64) -> SelectStatement {
        let mut statement = self.units();
        match step {
            Step::Held(sort, segment, cut) => self.held(&mut statement, sort, segment.clone(), cut.as_ref()),
            Step::Lacking(sort, after) => {
                let _lacking = statement.and_where(self.holds_now(sort.attribute).not());
                Self::from_unit(&mut statement, *after);
            }
            Step::Plain(after) => Self::from_unit(&mut statement, *after),
        }
        let _limited = statement.limit(wanted);
        statement
    }

    /// The units of the kind, in the wall, that the grant reaches and every filter but the ordered fact's holds of.
    fn units(&self) -> SelectStatement {
        let mut statement = Query::select();
        let _from = statement.columns(Start::<Read>::columns().into_iter().map(|column| (StartColumn::Table, column))).from(StartColumn::Table);
        let _wall = statement.and_where(wall::holds(self.wall, (StartColumn::Table, StartColumn::Wall)));
        let _kind = statement.and_where(Expr::col((StartColumn::Table, StartColumn::Kind)).eq(Cell::Text(self.kind.clone()).value()));
        if let Reach::Units(units) = &self.reach {
            let _reached = statement.and_where(Expr::col((StartColumn::Table, StartColumn::Unit)).is_in(units.iter().map(|unit| Cell::Id(*unit).value())));
        }
        for filter in &self.filters {
            let ordered_here = self.sort.as_ref().is_some_and(|sort| sort.attribute == filter.attribute);
            if !ordered_here {
                let _filtered = statement.and_where(Expr::exists(self.current(filter.attribute, Some(&filter.test))));
            }
        }
        statement
    }

    /// The select of the current asserted fact of `attribute` of the unit the outer statement reads, held to `test` when one is
    /// given: the rule of a current fact is `Lined::current`'s, the unit the outer statement's.
    fn current(&self, attribute: Uuid, test: Option<&Test>) -> SelectStatement {
        let line = FactColumn::Table.into_iden();
        let mut narrowed = Expr::col((FactColumn::Table, FactColumn::Unit))
            .equals((StartColumn::Table, StartColumn::Unit))
            .and(Expr::col((FactColumn::Table, FactColumn::Attribute)).eq(Cell::Id(attribute).value()))
            .and(Expr::col((FactColumn::Table, FactColumn::Stance)).eq(Stance::Assert.number()));
        if let Some(test) = test {
            narrowed = narrowed.and(Self::holds(test, &line));
        }
        Lined::Facts.current(self.wall, [FactColumn::Unit.into_iden()], narrowed)
    }

    /// The condition that the unit the outer statement reads holds the fact `attribute` now.
    fn holds_now(&self, attribute: Uuid) -> SimpleExpr {
        Expr::exists(self.current(attribute, None))
    }

    /// The units in the order of their id, from the unit a cursor stands on.
    fn from_unit(statement: &mut SelectStatement, after: Option<Uuid>) {
        if let Some(unit) = after {
            let _after = statement.and_where(Expr::col((StartColumn::Table, StartColumn::Unit)).gt(Cell::Id(unit).value()));
        }
        let _ordered = statement.order_by((StartColumn::Table, StartColumn::Unit), Order::Asc);
    }
}
