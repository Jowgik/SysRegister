// Correct case: a sealed type in a public module, named by its module path.
#[derive(Debug)]
pub struct Token(u64);

impl Token {
    pub fn value(&self) -> u64 {
        self.0
    }
}
