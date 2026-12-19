// expect: E0004 `Duplicates::Refused` not covered
// Item 3: whether two nodes may hold the same members is a closed choice: a match that leaves a case out does not compile.
pub fn wrong(duplicates: unit::membership::Duplicates) -> i64 {
    match duplicates {
        unit::membership::Duplicates::Allowed => 1,
    }
}
