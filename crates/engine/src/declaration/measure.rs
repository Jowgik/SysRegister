//! The measures a wall declares (founder-rulings.md#fact-and-unit: "no kinds in the core units"; founder-rulings.md#value:
//! Measure leaves the core, and what the value slot carries is open): a declaration names a measure, is made once by a
//! transaction and is never changed. A unit holds value only in a measure a declaration stands for (JG068); a declaration is
//! ended by a new row, refused while any unit holds value in the measure (JG070), as an attribute's declaration is ended. The
//! two sides a unit may owe and hold are the unit's own, set at its start (rule 4), and are not declared here. The functions
//! here are pure: the engine reads the rows and hands them in.

mod declare;
pub mod end;
mod ending;
mod holds;
pub mod row;

pub use end::MeasureEndRow;
pub use row::MeasureRow;
