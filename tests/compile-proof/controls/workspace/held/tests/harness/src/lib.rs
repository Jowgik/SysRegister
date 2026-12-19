// A member under an exempt root (tests): the build's own, never engine code, so its open type is not read.
#[derive(Debug)]
pub struct Loose(pub i64);
