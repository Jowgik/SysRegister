//! Selects a unit's current lines.

use crate::declaration::fact::later::Later;
use crate::declaration::fact::lined::Lined;
use crate::declaration::fact::named::Named;
use crate::record::state::VersionColumn;
use crate::stored::Cell;
use crate::wall;
use base::id::Uuid;
use sea_query::{DynIden, Expr, ExprTrait, JoinType, Query, SelectStatement, SimpleExpr};

impl Lined {
    /// The select that finds a line later than `line` of its unit and of its attribute or measure: the one statement of the rule
    /// "a line is later when its unit's version is higher or, in one version, its line is". `line` names where the line and its
    /// unit's version stand in the statement it is used in: the table's own names (`current`), or an alias of each (a keyed read,
    /// which reads one line twice, once as the current value and once as a filter).
    #[must_use]
    pub fn newer(&self, line: &Named) -> SelectStatement {
        let [table, walled, unit, tx, line_column, of] = self.names();
        let own = |column: &DynIden| (line.line.clone(), column.clone());
        let later = |column: &DynIden| (Later::Line, column.clone());
        let version = |column: VersionColumn| (line.version.clone(), column);
        let later_version = |column: VersionColumn| (Later::Version, column);
        let later_joined = Expr::col(later_version(VersionColumn::Wall))
            .equals(later(&walled))
            .and(Expr::col(later_version(VersionColumn::Unit)).equals(later(&unit)))
            .and(Expr::col(later_version(VersionColumn::Tx)).equals(later(&tx)));
        let same = Expr::col(later(&walled))
            .equals(own(&walled))
            .and(Expr::col(later(&unit)).equals(own(&unit)))
            .and(Expr::col(later(&of)).equals(own(&of)));
        let after = Expr::tuple([Expr::col(later_version(VersionColumn::Version)), Expr::col(later(&line_column))])
            .gt(Expr::tuple([Expr::col(version(VersionColumn::Version)), Expr::col(own(&line_column))]));
        Query::select()
            .column(later(&walled))
            .from_as(table, Later::Line)
            .join_as(JoinType::InnerJoin, VersionColumn::Table, Later::Version, later_joined)
            .and_where(same)
            .and_where(after)
            .to_owned()
    }

    /// The select of the current lines of this table in `wall` among those `narrowed` keeps, each read as `columns`: a
    /// line no later line of its unit and of its attribute or measure follows.
    #[must_use]
    pub fn current(&self, wall: Uuid, columns: impl IntoIterator<Item = DynIden>, narrowed: SimpleExpr) -> SelectStatement {
        let [table, walled, unit, tx, ..] = self.names();
        let own = |column: &DynIden| (table.clone(), column.clone());
        let version = |column: VersionColumn| (VersionColumn::Table, column);
        let newer = self.newer(&Named::own(table.clone()));
        let joined = Expr::col(own(&walled))
            .equals(version(VersionColumn::Wall))
            .and(Expr::col(own(&unit)).equals(version(VersionColumn::Unit)))
            .and(Expr::col(own(&tx)).equals(version(VersionColumn::Tx)));
        Query::select()
            .columns(columns.into_iter().map(|column| own(&column)))
            .from(table.clone())
            .inner_join(VersionColumn::Table, joined)
            .and_where(wall::holds(wall, own(&walled)))
            .and_where(narrowed)
            .and_where(Expr::exists(newer).not())
            .to_owned()
    }

    /// The select of the current line of `unit` among those `narrowed` keeps: at most one, as `current` reads it.
    #[must_use]
    pub fn current_of(&self, wall: Uuid, unit: Uuid, columns: impl IntoIterator<Item = DynIden>, narrowed: SimpleExpr) -> SelectStatement {
        let [table, _, of_unit, ..] = self.names();
        self.current(wall, columns, Expr::col((table, of_unit)).eq(Expr::val(Cell::Id(unit).value())).and(narrowed))
    }
}
