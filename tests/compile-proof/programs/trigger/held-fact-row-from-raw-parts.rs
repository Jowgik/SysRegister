// expect: E0624 associated function `of` is private
// An atom's fact row is made only by its atom (`fact_rows`) or read back from the store: no caller builds one from raw parts.
pub fn wrong(wall: base::id::Uuid, trigger: base::id::Uuid, fact: base::fact::Fact) -> trigger::fact::Row {
    trigger::fact::Row::of(wall, trigger, fact)
}
