// expect: E0451 private
// An act reaches the writer only as its parser made it from the request's bytes (`contract::wire::Act::parse`, core-rules.md bar 11): no
// caller builds one around the parser with a command and no second factor of its own.
pub fn wrong() -> contract::wire::Act {
    contract::wire::Act { command: loop {}, factor: loop {} }
}
