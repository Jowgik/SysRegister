// expect: compiles
// Beside the wrong program: a command's row is made from the header of the transaction its act made, which holds the wall and the
// transaction together.
pub fn right(
    header: &transaction::Header<engine::cause::Cause, base::mark::Read>,
    command: &engine::command::Command,
    wrap: &engine::keys::WrapKey,
    marks: &engine::command::bytes::Marks<'_>,
) {
    drop(engine::recorded::row::command_row::CommandRow::of_sealed(header, command, wrap, marks));
}
