// Fixture of the negative control of ban 17: shapes beside the planted wrappers that the ban text does not name. None may be caught.
// Not compiled; only parsed.

pub struct TwoFieldsTuple(Id, Id);

pub struct TwoFieldsNamed {
    first: Id,
    second: Id,
}

pub struct UnitStruct;

pub struct NoFieldsNamed {}

pub struct NoFieldsTuple();

pub enum TwoVariants {
    First(Id),
    Second(Id),
}

pub enum OneVariantNoValue {
    Only,
}

pub enum OneVariantTwoValues {
    Only(Id, Id),
}

pub enum OneVariantNoFields {
    Only {},
}

pub enum NoVariants {}

pub struct ThreeFields {
    id: Id,
    time: Time,
    wall: Wall,
}

// Test code is outside the ban ("outside tests", the task of this check).
#[cfg(test)]
mod tests {
    struct TestOnlyWrapper(Id);

    enum TestOnlyEnum {
        Only(Id),
    }
}

#[cfg(test)]
struct AnotherTestOnlyWrapper(Id);

#[test]
fn a_test() {
    struct LocalToATest(Id);
}
