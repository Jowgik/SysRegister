// expect: compiles
// Beside the wrong programs of this crate: the one way a stored outcome can be wrong, a number no refusal has, is a case of the refusal enum.
pub fn unknown() -> transaction::refusal::Refusal { transaction::refusal::Refusal::CauseNumberUnknown }
