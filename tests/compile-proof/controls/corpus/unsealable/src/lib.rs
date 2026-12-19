// Seeded defect: shapes no program can seal or the generator does not write: a unit struct, a struct with no field, a
// generic type with a bound, an enum with no variant, a union.
#[derive(Debug)]
pub struct Marker;

#[derive(Debug)]
pub struct Nothing {}

#[derive(Debug)]
pub struct Wrapped<T: Clone>(T);

#[derive(Debug)]
pub enum Never {}

pub union Either {
    pub small: u8,
    pub large: u64,
}
