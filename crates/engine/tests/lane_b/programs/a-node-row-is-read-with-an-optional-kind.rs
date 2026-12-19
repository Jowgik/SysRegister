// expect: E0308 mismatched types
// A node's row holds its kind: a row made of `None` is no row.
pub fn wrong(wall: base::id::Uuid, id: base::id::Uuid) -> node::Header<base::mark::Read> {
    node::Header::stored(wall, id, None)
}
