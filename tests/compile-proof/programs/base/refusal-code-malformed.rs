// expect: E0308 mismatched types
// A refusal's number is read from its code at compile time (base::code_number): a code that is not `JG` and digits does not
// build, so no refusal stands on a number made of a malformed code, and nothing parses a number from text at run time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wrong {
    Malformed,
}

base::coded! {
    Wrong passes []
    Malformed = "JG9x1",
}
