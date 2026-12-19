// expect: E0451 of struct `WallKinds` are private
// The kinds a wall holds are made only by `WallKinds::of` and grown by `declared` and `moved`: `WallKinds` has no public field, so no wall holds a kind version it did not take by an act.
pub fn wrong(wall: base::id::Uuid) -> engine::kind_rules::kinds::WallKinds {
    engine::kind_rules::kinds::WallKinds { wall, project: loop {}, in_force: std::collections::BTreeMap::new() }
}
