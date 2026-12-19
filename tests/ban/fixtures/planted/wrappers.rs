// Fixture of the negative control of ban 17: one planted wrapper of each shape. Each must be caught, at its line.
// Not compiled; only parsed.

pub struct TupleWrapper(Id);

pub struct NamedWrapper {
    id: Id,
}

pub enum EnumTupleWrapper {
    Only(Id),
}

pub enum EnumNamedWrapper {
    Only { id: Id },
}

pub mod nested {
    pub struct InsideAModule(Id);
}

pub fn holds_a_local_type() {
    struct InsideAFunction(Id);
}

pub struct GenericWrapper<T>(T);

pub struct PrivateWrapper(i64);

// A wrapper in a block that is not test code is caught; the same shape in test code is not (see allowed/shapes.rs).
#[cfg(not(test))]
pub struct NotTestCode(Id);
