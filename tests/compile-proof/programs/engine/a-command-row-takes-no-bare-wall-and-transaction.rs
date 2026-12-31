// expect: E0061 takes 4 arguments but 5 arguments were supplied
// A function that has the atom owning a wall and a transaction takes the atom (founder, 2026-12-23: "yes. fix it. our goal is make the
// codebase correct, clean, strict and very explicit with ssot."): a wall and a transaction given as two bare ids, here swapped, are not
// a program.
pub fn wrong(
    header: &transaction::Header<engine::cause::Cause, base::mark::Read>,
    command: &engine::command::Command,
    wrap: &engine::keys::WrapKey,
    marks: &engine::command::bytes::Marks<'_>,
) {
    drop(engine::recorded::row::command_row::CommandRow::of_sealed(header.id(), header.wall(), command, wrap, marks));
}
