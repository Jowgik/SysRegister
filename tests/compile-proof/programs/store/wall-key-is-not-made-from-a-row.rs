// expect: E0599 no associated function or constant named `from_row` found for struct `WallKey` in the current scope
// The wall key is held by the key service outside the database: no row type makes one.
pub fn wrong() -> store::tag::WallKey {
    store::tag::WallKey::from_row()
}
