// expect: E0451 fields `source`, `declaring`, `project` and `held` of struct `engine::kind_rules::carried::Carried` are private
// A kind version carried by an act is made only from a version (`Carried::declared` and `Carried::moved`): `Carried` has no public field, so no act carries a body that is no version's, or a number the shelf did not give.
pub fn wrong() -> engine::kind_rules::carried::Carried {
    engine::kind_rules::carried::Carried { source: loop {}, declaring: loop {}, project: loop {}, held: loop {} }
}
