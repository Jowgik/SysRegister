// expect: compiles
// Beside wall-key-is-never-cloned.rs: a wall's key is made from its bytes and moves whole to its one owner.
pub fn right(wall: base::id::Uuid) -> store::tag::WallKey {
    store::tag::WallKey::new(wall, [0_u8; 32])
}
