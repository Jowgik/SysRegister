// expect: compiles
// Beside the malformed code: a refusal whose code is one of `base::Code` builds, and its number is that code's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Right {
    WellFormed,
}

base::coded! {
    Right passes []
    WellFormed = base::Code::IdMalformed,
}

pub const NUMBER: i64 = Right::WellFormed.number();
