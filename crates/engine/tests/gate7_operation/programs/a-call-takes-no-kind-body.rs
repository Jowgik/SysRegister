// expect: E0308 mismatched types
// design.md 4.2: the wall writer expands an operation from the version it holds, so a caller names the kind and hands in none:
// `Command::calling` takes the kind's name, a text, and a kind body in its place is not a program.
pub fn wrong(command: engine::command::Command, kind: unit::operations::Operation) -> Result<engine::command::Command, base::refusal::Refusal> {
    command.calling(kind, 1, action::operation::Operation::Start, &[])
}
