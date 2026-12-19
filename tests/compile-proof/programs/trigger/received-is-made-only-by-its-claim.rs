// expect: E0599 no associated function or constant named `new` found for struct `Received` in the current scope
// A received claim is made only by its claim, signed or delivered with its proof's bytes (founder-rulings.md#no-sql-and-strict-code, "no direct
// row. put all through engine"): no caller pairs a claim with a proof it holds apart.
pub fn wrong(claim: trigger::claim::Claim, proof: trigger::claim::Proof) -> trigger::claim::Received {
    trigger::claim::Received::new(claim, proof)
}
