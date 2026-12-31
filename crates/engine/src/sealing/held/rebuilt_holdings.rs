//! Making the wall's holdings again from its paths.

use crate::refusal::Refusal;
use crate::sealing::grouped::{Grouped, grouped_of};
use crate::store::{Prepared, Work};
use base::id::Uuid;
use base::mark::Read;
use record::path::{Nets, Path};
use record::refusal::Refusal as RecordRefusal;
use record::start::Start;
use record::value::{Holding, Sides};
use sea_query::Query;
use std::collections::BTreeMap;
use store::stored::Stored;
use store::transaction::path::Column as PathColumn;

impl Work {
    /// The holding of each of `units` in each measure it holds in, made from the paths of the wall's transactions through the
    /// writer's own netting (`Nets`, design.md section 5): each transaction's paths come to one net per unit and measure, in 128
    /// bits, and a holding is the sum of its unit's nets, held to the unit's sides and to an amount once, at the end. The sum
    /// takes no order of the transactions, so it is the holding the writer left whatever order the store gives the rows. A
    /// holding row is derived from the paths, so no holding row is read (design.md E4, section 11); a path row whose tag fails
    /// is left out by a read around it, and the units of its act are held out by the audit and given no holding here.
    ///
    /// # Errors
    /// The database's refusal, `RowTagFailed` when a path row fails its tag in a read that refuses it, `AmountOverflow` when a
    /// sum does not fit 128 bits or an amount, or the units' refusal of a holding.
    pub(crate) async fn rebuilt_holdings(&mut self, units: &[&Start<Read>]) -> Result<BTreeMap<(Uuid, Uuid), Holding>, Refusal> {
        let wall = self.wall();
        let sides: BTreeMap<Uuid, Sides> = units.iter().map(|start| (start.unit(), start.sides())).collect();
        let select = Prepared::select(&Query::select().columns(transaction::path::Row::<Read>::columns()).from(PathColumn::Table).and_where(store::wall::holds(wall, PathColumn::Wall)).to_owned())?;
        let stored: Vec<transaction::path::Row<'_, Read>> = self.select(select).await?;
        let by_transaction = grouped_of([], stored.into_iter().map(|row| (row.transaction(), row.into_path())).collect(), |(tx, _path)| *tx);
        let mut sums: BTreeMap<(Uuid, Uuid), i128> = BTreeMap::new();
        for (tx, paths) in by_transaction.into_groups() {
            let paths: Vec<Path> = paths.into_iter().map(|(_tx, path)| path).collect();
            let nets = Nets::of(wall, tx, &paths)?;
            for (unit, measure, net) in nets.measured().filter(|(unit, _measure, _net)| sides.contains_key(unit)) {
                let sum = sums.entry((unit, measure)).or_insert(0);
                *sum = sum.checked_add(net).ok_or(RecordRefusal::AmountOverflow)?;
            }
        }
        let mut rebuilt = BTreeMap::new();
        for ((unit, measure), sum) in sums {
            let own = sides.get(&unit).ok_or(RecordRefusal::UnitUnknown)?;
            let balance = base::amount::parse_minor(i64::try_from(sum).map_err(|_beyond| RecordRefusal::AmountOverflow)?)?;
            let _first = rebuilt.insert((unit, measure), Holding::open(own, measure, balance)?);
        }
        Ok(rebuilt)
    }
}
