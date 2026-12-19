// expect: compiles
// Beside class-match-leaves-a-class-out.rs: the same match with every class named.
pub fn right(class: unit::shelf::Class) -> i64 {
    match class {
        unit::shelf::Class::Entity => 1,
        unit::shelf::Class::Membership => 2,
        unit::shelf::Class::Operation => 3,
        unit::shelf::Class::Transaction => 4,
        unit::shelf::Class::Agent => 5,
        unit::shelf::Class::Trigger => 6,
    }
}
