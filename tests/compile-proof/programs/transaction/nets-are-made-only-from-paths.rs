// expect: E0308 mismatched types
// The nets a holding changes by are made from the paths of a transaction and from nothing else: they cannot be made from a map
// a caller built by hand.
pub fn wrong() -> Result<record::path::Nets, transaction::refusal::Refusal> {
    record::path::Nets::of(loop {}, loop {}, &std::collections::BTreeMap::<base::id::Uuid, i64>::new())
}
