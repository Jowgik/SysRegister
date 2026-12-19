// expect: E0599 no method named `balances` found
// design.md section 5: each measure sums to zero per act, across the units of every kind. A kind that summed the legs of its own
// units alone would refuse a path between two kinds; `Held` has no such method, the judge sums each measure once.
pub fn wrong(held: &engine::kind_rules::kinds::Held) {
    let _sum = held.balances(&[]);
}
