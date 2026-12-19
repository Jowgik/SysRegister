// expect: E0004 non-exhaustive patterns: `Class::Trigger` not covered
// The generic classes are a closed set: a match over them that leaves one out is not a program, so a class added to the crates is a
// build error wherever the classes are matched (design.md section 4, "Generic unit kinds").
pub fn wrong(class: unit::shelf::Class) -> i64 {
    match class {
        unit::shelf::Class::Entity => 1,
        unit::shelf::Class::Membership => 2,
        unit::shelf::Class::Operation => 3,
        unit::shelf::Class::Transaction => 4,
        unit::shelf::Class::Agent => 5,
    }
}
