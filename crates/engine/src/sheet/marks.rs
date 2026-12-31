//! What the rows of a sheet name and can be named by, as the references of the schema see them: how the writer's pipe knows that one
//! batch waits for another. A child of the sheet, so it reads the sheet's rows and the sheet names no schema.

use super::Sheet;
use crate::bind::Param;
use crate::refusal::Refusal;
use crate::schema::References;
use base::refusal::Refusal as UnitRefusal;
use std::collections::HashSet;

/// What a sheet's rows name and what they can be named by, as the references of the schema see them: a key for each pair of a
/// table and the values of the columns a reference names.
#[derive(Debug)]
pub struct Marks {
    /// The rows the sheet's rows hold references to.
    holds: HashSet<Vec<u8>>,
    /// The rows the sheet writes that a reference can name.
    names: HashSet<Vec<u8>>,
}

impl Marks {
    /// Whether a row of `self` holds a reference to a row `other` writes.
    pub(crate) fn needs(&self, other: &Self) -> bool {
        self.holds.iter().any(|held| other.names.contains(held))
    }
}

/// The key of the row a reference names, as one row's values give it.
#[derive(Debug)]
pub enum Keyed {
    /// The label and the values of the columns the reference names.
    Held(Vec<u8>),
    /// A value of those columns is absent: a reference with an absent column holds nothing, so the row gives no key.
    Nothing,
}

impl Keyed {
    /// `values` of one row at `places`, joined after `label`.
    fn of(label: &[u8], row: &[Param], places: &[usize]) -> Result<Self, Refusal> {
        let mut key = label.to_vec();
        for place in places {
            match row.get(*place).ok_or(UnitRefusal::StatementMismatch)? {
                Param::Absent(_carrying) => return Ok(Self::Nothing),
                Param::Flag(held) => key.extend([1, u8::from(*held)]),
                Param::Int(held) => {
                    key.push(2);
                    key.extend(held.to_be_bytes());
                }
                Param::Text(held) => {
                    key.push(3);
                    key.extend(held.len().to_be_bytes());
                    key.extend(held.as_bytes());
                }
                Param::Bytes(held) => {
                    key.push(4);
                    key.extend(held.len().to_be_bytes());
                    key.extend(held);
                }
            }
        }
        Ok(Self::Held(key))
    }

    /// The key put into `keys`; a row that gives none puts nothing.
    fn put(self, keys: &mut HashSet<Vec<u8>>) {
        match self {
            Self::Held(key) => {
                let _new = keys.insert(key);
            }
            Self::Nothing => {}
        }
    }
}

impl Sheet {
    /// The references the rows of this sheet hold and the rows they can be named by.
    ///
    /// # Errors
    /// `StatementMismatch` for a reference whose columns the table does not have.
    pub(crate) fn marks(&self, references: &References) -> Result<Marks, Refusal> {
        let mut marks = Marks { holds: HashSet::new(), names: HashSet::new() };
        for table in &self.tables {
            let shape = &table.shape;
            let places = |names: &[String]| -> Result<Vec<usize>, Refusal> {
                names.iter().map(|name| shape.places.get(name).copied().ok_or_else(|| UnitRefusal::StatementMismatch.into())).collect()
            };
            let holds = references.held_by(&shape.table)?.iter().map(|reference| Ok((places(reference.columns())?, reference.label()))).collect::<Result<Vec<_>, Refusal>>()?;
            let named = references.naming(&shape.table)?.iter().map(|reference| Ok((places(reference.target_columns())?, reference.label()))).collect::<Result<Vec<_>, Refusal>>()?;
            for row in table.params.chunks(shape.width()) {
                for (places, label) in &holds {
                    Keyed::of(label, row, places)?.put(&mut marks.holds);
                }
                for (places, label) in &named {
                    Keyed::of(label, row, places)?.put(&mut marks.names);
                }
            }
        }
        Ok(marks)
    }
}
