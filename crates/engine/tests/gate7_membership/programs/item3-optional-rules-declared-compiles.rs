// expect: compiles
// Beside the three above: the two optional connection rules are set by their own methods and read by their own accessors.
pub fn right(kind: unit::membership::Membership) -> (unit::membership::Pairs, unit::membership::Duplicates) {
    let kind = kind.pairs_once().no_duplicate_nodes();
    (kind.pairs(), kind.duplicates())
}
