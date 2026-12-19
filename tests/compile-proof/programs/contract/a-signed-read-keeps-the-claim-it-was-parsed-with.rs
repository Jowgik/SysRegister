// expect: E0616 field `received`
// A signed read is made only by its route's parser (`contract::wire::read`, `contract::wire::outcome`), which binds its claim to the wall
// of the path and to the hash of what it reads: no caller replaces the claim after the parse, so the key check proves the claim
// the request carried.
pub fn wrong(read: &mut contract::wire::Read, other: trigger::claim::Received) {
    read.received = other;
}
