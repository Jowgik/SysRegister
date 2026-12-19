// expect: E0599 no method named `with_hash` found
// A command's hash is the one formula over what the command holds (design.md E1; founder-rulings.md#trigger-and-action, "B is
// ok."): it is read from the command, and no call gives a command a hash of the caller's choosing.
pub fn wrong(command: engine::command::Command, hash: [u8; 32]) -> engine::command::Command {
    command.with_hash(hash)
}
