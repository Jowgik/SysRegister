// expect: E0616 field `pairs` of struct `unit::membership::Membership` is private
// Item 3: the pair rule of a declared kind is a private field, set only by `pairs_once` and `no_duplicate_nodes`.
pub fn wrong(kind: unit::membership::Membership) -> unit::membership::Pairs {
    kind.pairs
}
