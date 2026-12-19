//! What a wall declares, as the engine decides it (founder-rulings.md#atoms-and-units, 2026-11-12: "phone=abc accepted fails my
//! corrected test.", "limits must be set to pass my enforced test"): the facts a unit may state, each with its type and its
//! limits, and the measures a unit may hold value in. A fact outside the declarations is refused (JG056) and a fact outside its
//! declaration's limits is refused with the limit's code (JG072 to JG084); a declaration is never changed, it is ended by a new
//! row, refused while any unit holds a current fact of it (JG057) or value in it (JG070). The declaration crate holds the pure
//! decisions and makes the rows (`Declarations`); this module holds the rows they are decided from. They are read once, when
//! the wall's writer loads its memory, and kept by the writer's own writes (design.md section 8: "Decisions read memory, never
//! the database."), so a declaration or an end taken out of the store around the engine changes no decision. The wall's one
//! writer applies one command at a time, so a fact reads the declarations shared and a declaration or an end reads them alone
//! without a lock (founder-rulings.md#transaction, "2. W1"). An act that declares or ends does nothing else, and the compiler
//! holds it (JG064 is retired): `DeclaringContent` has no call to start a unit, change one or move value, so no fact of the
//! same act can use a declaration the act is making and none can slip past the end it is making. A fact declaration and a
//! measure are no unit: a declaration names no start, and a fact or a holding naming one no declaration stands for is refused
//! (JG056, JG068).

use crate::command::{Declare, End, Content};
use crate::halt::Halt;
use base::fact::Need;
use crate::refusal::Refusal;
use crate::store::{Prepared, Work};
use crate::declaration::{Declarations, Terms};
use crate::declaration::end::{Declared as EndDeclared, Endable, Ended, Ending};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use crate::declaration::fact::{FactDeclarationRow, FactEndRow};
use crate::declaration::measure::{MeasureEndRow, MeasureRow};
use base::mark::Read;
use base::id::Uuid;
use record::fact::FactRow;
use record::value::HoldingRow;
use sea_query::Query;
use store::declaration::end::{EndColumn, Ends};
use store::declaration::fact::FactDeclarationColumn;
use store::declaration::measure::MeasureColumn;
use store::stored::Stored;
use store::wall;
use transaction::Header;

/// Every declaration of a wall and every end that names one, as the record holds them: what the writer decides a command's
/// facts, measures, declarations and ends from. Read once by `Work::declared`, at the load, and grown only by `keep`, with
/// what an applied act wrote. Each declaration is held by what it stands for (an attribute, a measure) and its (transaction,
/// line), and each end by the (transaction, line) of the declaration it names, the one key an end states (`Ending`), so the
/// declarations of an attribute, the declaration an end names and the end that names a declaration are each read by gets, never
/// searched for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared {
    facts: Named<FactDeclarationRow<Read>>,
    fact_ends: BTreeMap<Ending, FactEndRow<Read>>,
    measures: Named<MeasureRow<Read>>,
    measure_ends: BTreeMap<Ending, MeasureEndRow<Read>>,
}

/// A declaration row: what it stands for, the name it is held under.
pub trait Naming: EndDeclared {
    /// What the row declares: its attribute or its measure.
    fn name(&self) -> Uuid;
}

impl Naming for FactDeclarationRow<Read> {
    fn name(&self) -> Uuid {
        self.declaration().attribute()
    }
}

impl Naming for MeasureRow<Read> {
    fn name(&self) -> Uuid {
        self.measure()
    }
}

/// Declarations of one table, each by what it stands for and its (transaction, line), and what each (transaction, line) stands
/// for: the key an end states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named<R> {
    rows: BTreeMap<Uuid, BTreeMap<Ending, R>>,
    named: BTreeMap<Ending, Uuid>,
}

impl<R: Naming> Named<R> {
    /// No declaration.
    const fn none() -> Self {
        Self { rows: BTreeMap::new(), named: BTreeMap::new() }
    }

    /// `rows`, each held under its own name.
    fn of_rows(rows: Vec<R>) -> Self {
        let mut named = Self::none();
        named.extend(rows);
        named
    }

    /// `rows` held, each under its own name.
    fn extend(&mut self, rows: impl IntoIterator<Item = R>) {
        for row in rows {
            let (name, at) = (row.name(), Ending::of(&row));
            let _before = self.named.insert(at.clone(), name);
            match self.rows.entry(name) {
                Entry::Occupied(mut held) => {
                    let _same = held.get_mut().insert(at, row);
                }
                Entry::Vacant(first) => {
                    let _new = first.insert(BTreeMap::from([(at, row)]));
                }
            }
        }
    }

    /// Every declaration of `name`, in (transaction, line) order.
    fn of(&self, name: Uuid) -> impl Iterator<Item = &R> {
        self.rows.get(&name).into_iter().flat_map(BTreeMap::values)
    }

    /// The declaration at `at`, when one is there.
    fn at(&self, at: &Ending) -> Option<&R> {
        self.named.get(at).and_then(|name| self.rows.get(name)).and_then(|rows| rows.get(at))
    }

    /// Every declaration held.
    fn every(&self) -> impl Iterator<Item = &R> {
        self.rows.values().flat_map(BTreeMap::values)
    }
}

impl Work {
    /// The wall's declarations and their ends, each row checked against its tag: read once, when the writer loads its memory.
    ///
    /// # Errors
    /// The database's refusal; `RowTagFailed` when a row fails its tag; the declaration unit's refusal of a row it cannot read.
    pub(crate) async fn declared(&mut self) -> Result<Declared, Refusal> {
        let wall = self.wall();
        let facts = Query::select().columns(<FactDeclarationRow>::columns()).from(FactDeclarationColumn::Table).and_where(wall::holds(wall, FactDeclarationColumn::Wall)).to_owned();
        let measures = Query::select().columns(<MeasureRow>::columns()).from(MeasureColumn::Table).and_where(wall::holds(wall, MeasureColumn::Wall)).to_owned();
        let ends = |table: Ends| Query::select().columns(<FactEndRow>::columns()).from(table).and_where(wall::holds(wall, EndColumn::Wall)).to_owned();
        let fact_ends: Vec<FactEndRow<Read>> = self.select(Prepared::select(&ends(Ends::Fact))?).await?;
        let measure_ends: Vec<MeasureEndRow<Read>> = self.select(Prepared::select(&ends(Ends::Measure))?).await?;
        Ok(Declared {
            facts: Named::of_rows(self.select(Prepared::select(&facts)?).await?),
            fact_ends: fact_ends.into_iter().map(|row| (row.ends(), row)).collect(),
            measures: Named::of_rows(self.select(Prepared::select(&measures)?).await?),
            measure_ends: measure_ends.into_iter().map(|row| (row.ends(), row)).collect(),
        })
    }
}

impl Declared {
    /// No declaration: a wall before its load.
    #[must_use]
    pub const fn none() -> Self {
        Self { facts: Named::none(), fact_ends: BTreeMap::new(), measures: Named::none(), measure_ends: BTreeMap::new() }
    }

    /// The declarations of `wall` that stand for `attributes` and `measures`, which a command's facts and lines name, each read by
    /// its own key. `built_in` are the declarations the engine holds for the wall with no act of its own, by attribute
    /// (`Memory::built_in_of`).
    ///
    /// # Errors
    /// The refusal of `Terms::of`: two standing declarations of one attribute or one measure.
    pub fn terms(&self, wall: Uuid, attributes: &[Uuid], measures: &[Uuid], built_in: &BTreeMap<Uuid, FactDeclarationRow<Read>>) -> Result<Terms, crate::declaration::refusal::Refusal> {
        let attributes: BTreeSet<Uuid> = attributes.iter().copied().collect();
        let measures: BTreeSet<Uuid> = measures.iter().copied().collect();
        let facts = attributes.iter().flat_map(|attribute| self.facts.of(*attribute).chain(built_in.get(attribute))).cloned().collect();
        let measured = measures.iter().flat_map(|measure| self.measures.of(*measure)).cloned().collect();
        Terms::of(wall, facts, &self.fact_ends, measured, &self.measure_ends)
    }

    /// The attributes whose declarations stand and require their fact at a start (JG314).
    ///
    /// # Errors
    /// `AttributeAlreadyDeclared` when two standing declarations are of one attribute (`Endable::standing`).
    pub fn required_facts(&self, wall: Uuid) -> Result<Vec<Uuid>, crate::declaration::refusal::Refusal> {
        let required: Vec<FactDeclarationRow<Read>> = self.facts.every().filter(|row| matches!(row.declaration().need(), Need::Required)).cloned().collect();
        Ok(FactDeclarationRow::<Read>::standing(wall, required, &self.fact_ends)?.into_keys().collect())
    }

    /// Every row an act that declares or ends writes, made by the declaration crate from the transaction's header `by`; an end
    /// is held to what uses the declaration it names: `facts`, the current assertions of an attribute, and `held`, a holding
    /// of a measure.
    ///
    /// # Errors
    /// A declaration's own refusals (`AttributeAlreadyDeclared`, `MeasureAlreadyDeclared`); an end's (`DeclarationUnknown`,
    /// `DeclarationEnded`, `DeclarationInUse`, `MeasureDeclarationInUse`).
    pub fn declare(
        &self,
        by: &Header<crate::cause::Cause, base::mark::Lent>,
        command: &Content,
        facts: impl Fn(Uuid) -> Vec<FactRow<Read>>,
        held: impl Fn(Uuid) -> Vec<HoldingRow<Read>>,
    ) -> Result<Declarations, Halt> {
        let mut made = Declarations::by(by);
        for declaration in command.declarations() {
            match declaration {
                Declare::Fact(asked) => {
                    let declared = self.facts.of(asked.attribute()).cloned().collect();
                    made.fact(declared, &self.fact_ends, asked.clone())?;
                }
                Declare::Measure(asked) => {
                    let declared = self.measures.of(*asked).cloned().collect();
                    made.measure(declared, &self.measure_ends, *asked)?;
                }
                // The old trigger declaring door is retired (founder, 2026-12-17: "as this is the first public release, I don't see any
                // reason to keep old door"): a wall takes a trigger kind only by its move act (design.md 4.7), so an act through the
                // door is refused whole here, where every act's declarations are planned, and its refusal is recorded.
                Declare::Kind(_retired) => return Err(Halt::Rule(crate::cause::Cause::Kind(crate::kind_rules::refusal::Rule::Firing(crate::timed::refusal::Refusal::DeclaringDoorRetired)))),
            }
        }
        for ending in command.endings() {
            match ending {
                End::Fact(named) => {
                    let declared = self.facts.at(named);
                    let used: Vec<FactRow<Read>> = declared.iter().flat_map(|row| facts(row.declaration().attribute())).collect();
                    FactDeclarationRow::<Read>::end(&mut made, named, declared, &self.fact_ends, &used)?;
                }
                End::Measure(named) => {
                    let declared = self.measures.at(named);
                    let used: Vec<HoldingRow<Read>> = declared.iter().flat_map(|row| held(row.measure())).collect();
                    MeasureRow::<Read>::end(&mut made, named, declared, &self.measure_ends, &used)?;
                }
            }
        }
        Ok(made)
    }

    /// Keeps what an applied act declared and ended, as the store holds the rows once written.
    pub fn keep(&mut self, made: &Declarations) {
        let (facts, measures, fact_ends, measure_ends) = made.parts();
        self.facts.extend(facts.into_iter().map(FactDeclarationRow::kept));
        self.measures.extend(measures.into_iter().map(MeasureRow::kept));
        self.fact_ends.extend(fact_ends.into_iter().map(FactEndRow::kept).map(|row| (row.ends(), row)));
        self.measure_ends.extend(measure_ends.into_iter().map(MeasureEndRow::kept).map(|row| (row.ends(), row)));
    }
}
