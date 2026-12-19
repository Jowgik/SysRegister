// expect: E0451 private
// A kind declaration row is made only by `Declaration::of` (from a kind version its shelf numbered) or read back; its fields are
// private, so no row names a version the shelf did not number.
pub fn wrong(wall: base::id::Uuid, tx: base::id::Uuid, held: engine::kind_rules::kinds::Held) -> engine::kind_rules::row::Declaration {
    engine::kind_rules::row::Declaration { wall, tx, held, project: loop {}, mark: std::marker::PhantomData }
}
