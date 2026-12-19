// Correct case: a sealed type of a prototype, outside crates/.
#[derive(Debug)]
pub struct ProtoToken(u64);

impl ProtoToken {
    pub fn value(&self) -> u64 {
        self.0
    }
}
