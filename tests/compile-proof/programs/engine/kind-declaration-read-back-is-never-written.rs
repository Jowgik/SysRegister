// expect: E0277 is not satisfied
// design.md 4.7, "Changing a declaration is itself an act": a kind declaration is written only as a row its own constructor made
// from a kind version (`Declaration::of`, lent); a row read back from the store (`Declaration<Read>`) is never one the store writes.
pub fn wrong(row: &engine::kind_rules::row::Declaration<base::mark::Read>) {
    let _never = store::stored::Lends::insert(row);
}
