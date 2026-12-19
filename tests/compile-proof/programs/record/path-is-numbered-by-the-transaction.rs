// expect: E0624 associated function `numbered` is private
// A path is numbered by the transaction that holds it, never by a caller: the path has no public constructor.
pub fn wrong() -> record::path::Path { record::path::Path::numbered(loop {}, loop {}) }
