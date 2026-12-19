// expect: compiles
// Beside the malformed code: a refusal whose code is `JG` and digits builds, and its number is those digits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Right {
    WellFormed,
}

base::coded! {
    Right passes []
    WellFormed = "JG901",
}

pub const NUMBER: i64 = Right::WellFormed.number();
