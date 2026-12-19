// expect: E0061 takes 2 arguments but 1 argument was supplied
// Decided 2026-11-13c ("what declaration. type them"): every type takes a low and a high limit, so a time stated with its
// latest and no earliest is not a program (it was the runtime case "a time with no earliest", JG073).
pub fn wrong() -> engine::declaration::fact::StatedLimits {
    engine::declaration::fact::StatedLimits::time(10)
}
