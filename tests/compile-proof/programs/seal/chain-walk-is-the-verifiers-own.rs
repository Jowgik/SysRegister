// expect: E0624 is private
// The walk of the chain is a step of verifying, reached through verify_chain, intact and verify.
pub fn wrong() { let _walk = seal::verify::Chain::walk; }
