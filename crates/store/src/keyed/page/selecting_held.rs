//! Narrows a statement to the units that hold the ordered fact.

use crate::declaration::fact::{Lined, Named};
use crate::keyed::key::Key;
use crate::keyed::page::asked::Page;
use crate::keyed::page::cut::Cut;
use crate::keyed::page::direction::Direction;
use crate::keyed::page::inside::inside;
use crate::keyed::page::ordered::Ordered;
use crate::keyed::page::segment::{NEGATIVE_FROM, Segment};
use crate::keyed::page::sort::Sort;
use crate::keyed::page::value_test::Test;
use crate::record::fact::FactColumn;
use crate::record::start::StartColumn;
use crate::record::state::VersionColumn;
use crate::stored::Cell;
use base::fact::FactType;
use record::fact::Stance;
use sea_query::{Expr, ExprTrait, IntoIden, JoinType, Order, SelectStatement, SimpleExpr};

impl Page {
    /// The held step: the units joined to their current asserted fact of the ordered attribute, in its key order from the cursor.
    pub(super) fn held(&self, statement: &mut SelectStatement, sort: &Sort, segment: Segment, cut: Option<&Cut>) {
        let (line, version) = (Ordered::Line.into_iden(), Ordered::Version.into_iden());
        let at = |column: FactColumn| (Ordered::Line, column);
        let joined = Expr::col(at(FactColumn::Wall))
            .equals((StartColumn::Table, StartColumn::Wall))
            .and(Expr::col(at(FactColumn::Unit)).equals((StartColumn::Table, StartColumn::Unit)))
            .and(Expr::col(at(FactColumn::Attribute)).eq(Cell::Id(sort.attribute).value()))
            .and(Expr::col(at(FactColumn::Stance)).eq(Stance::Assert.number()));
        let versioned = Expr::col((Ordered::Version, VersionColumn::Wall))
            .equals(at(FactColumn::Wall))
            .and(Expr::col((Ordered::Version, VersionColumn::Unit)).equals(at(FactColumn::Unit)))
            .and(Expr::col((Ordered::Version, VersionColumn::Tx)).equals(at(FactColumn::Tx)));
        let _joined = statement.join_as(JoinType::InnerJoin, FactColumn::Table, Ordered::Line, joined).join_as(JoinType::InnerJoin, VersionColumn::Table, Ordered::Version, versioned);
        let _current = statement.and_where(Expr::exists(Lined::Facts.newer(&Named::aliased(line.clone(), version))).not());
        let bounded = Key::bounded_of(&line);
        let _typed = statement.and_where(match (&sort.key, &segment) {
            (Key::Whole, Segment::Negative) => bounded.gte(Cell::Bytes(vec![NEGATIVE_FROM]).value()),
            (Key::Whole, Segment::Other) => bounded.lt(Cell::Bytes(vec![NEGATIVE_FROM]).value()),
            (Key::Flag, Segment::Negative | Segment::Other) => bounded.is_not_null(),
            (Key::Words, Segment::Negative | Segment::Other) => Expr::col(at(FactColumn::Tag)).eq(FactType::Text.number()),
        });
        for filter in self.filters.iter().filter(|filter| filter.attribute == sort.attribute) {
            let _tested = statement.and_where(match &filter.test {
                Test::Whole { low, high } => match inside(*low, *high, segment.clone()) {
                    Some((least, most)) => Self::between(&line, least, most),
                    None => Self::nothing(),
                },
                Test::Flag(_) | Test::Words(_) => Self::holds(&filter.test, &line),
            });
        }
        let key = sort.key.of_line(&line);
        let unit: SimpleExpr = Expr::col(at(FactColumn::Unit));
        if let Some(cut) = cut {
            let (here, there) = (Expr::tuple([key.clone(), unit.clone()]), Expr::tuple([Expr::val(cut.value.cell().value()), Expr::val(Cell::Id(cut.unit).value())]));
            let _after = statement.and_where(match sort.direction {
                Direction::Rising => here.gt(there),
                Direction::Falling => here.lt(there),
            });
        }
        let order = match sort.direction {
            Direction::Rising => Order::Asc,
            Direction::Falling => Order::Desc,
        };
        let _ordered = statement.order_by_expr(key, order.clone()).order_by_expr(unit, order);
    }
}
