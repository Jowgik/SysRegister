// expect: E0308 mismatched types
// Adversarial (2026-11-14): a refusal's code is made only by its own `coded!` table, each code read at compile time: a table that
// names a code that is not one (no `JG` and digits) does not build, so no refusal shows a code its table did not number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Forged {
    Stands,
}

base::coded! {
    Forged passes []
    Stands = "not a code",
}
