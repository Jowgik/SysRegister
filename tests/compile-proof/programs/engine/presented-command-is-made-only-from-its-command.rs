// expect: E0451 fields `origination`, `hash`, `claimed` and `called` of struct `Presented` are private
// The hash the writer holds a trigger to is the hash of the command it runs: a presented command is made only by the command
// (`Command::received`), which rebuilds the hash from what it holds, so no caller pairs a trigger with a hash it picked.
// A caller overriding the fields of one it holds (struct update) is refused the same way.
pub fn wrong(origination: engine::command::Origination, hash: [u8; 32], other: engine::command::Presented) -> engine::command::Presented {
    engine::command::Presented { origination, hash: Ok(hash), ..other }
}
