// expect: compiles
// Beside the wrong programs: a tip resumed from a chain the verifier found intact, which only Chain::intact makes.
pub fn right(chain: &seal::verify::Intact) -> seal::tip::Tip { seal::tip::Tip::after(chain) }
pub fn verdict(chain: seal::verify::Chain, published: &seal::publish::Publication) -> Result<seal::verify::Verdict, seal::refusal::Refusal> {
    chain.intact(published)
}
