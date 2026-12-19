// expect: E0308 mismatched types
// The verifier is given what was published as a Publication; an Option of a head is not one.
pub fn wrong(chain: &seal::verify::Chain) -> Result<seal::verify::Report<std::convert::Infallible>, seal::refusal::Refusal> {
    let none: Option<seal::publish::Published> = None;
    chain.verify_chain(&none)
}
