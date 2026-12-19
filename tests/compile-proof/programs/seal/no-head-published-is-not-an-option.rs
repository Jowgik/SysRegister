// expect: E0308 mismatched types
// "No head published" is a named case of Publication, never an Option.
pub fn wrong(published: seal::publish::Publication) -> Option<seal::publish::Published> { published }
