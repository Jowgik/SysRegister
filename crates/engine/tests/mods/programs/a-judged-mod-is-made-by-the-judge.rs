// expect: E0451 private
// What a mod's judgment holds (its shift and the blocks it was judged against) is made by the judge from the kind and the standing, never by a caller's fields.
pub fn wrong() -> engine::kind_rules::judge::Judged {
    engine::kind_rules::judge::Judged { shift: loop {}, blocks: loop {} }
}
