// expect: E0616 field `origination` of struct `engine::command::Command` is private
// A command's origination, the signer that signs its hash or the trigger delivered with its proof, is a private field: it is
// given through `Command::new` and `Command::delivered` only, and no caller reads it or replaces it by assignment.
pub fn wrong(command: &mut engine::command::Command, origination: engine::command::Origination) {
    command.origination = origination;
}
