// expect: E0061 takes 3 arguments but 2 arguments were supplied
// Decided 2026-11-13c ("what declaration. type them"): a text is stated with every limit a text takes, its format with its
// length, so a text with no format is not a program (it was the runtime case "text with no format", JG073).
pub fn wrong() -> engine::declaration::fact::StatedLimits {
    engine::declaration::fact::StatedLimits::text(1, 10)
}
