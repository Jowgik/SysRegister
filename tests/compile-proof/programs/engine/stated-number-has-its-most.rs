// expect: E0061 takes 2 arguments but 1 argument was supplied
// Decided 2026-11-13c ("what declaration. type them"): every type takes a low and a high limit, so a number stated with
// its least and no most is not a program (it was the runtime case "a number with no most", JG073).
pub fn wrong() -> engine::declaration::fact::StatedLimits {
    engine::declaration::fact::StatedLimits::number(1)
}
