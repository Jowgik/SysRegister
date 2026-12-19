// expect: E0624 is private
// Decided 2026-11-13d (founder-rulings.md#the-test, "no caller states a time"): a plan is built at a time inside a wall's
// database transaction, and only the wall's writer begins one, so a caller cannot build a plan at a time of its own.
pub async fn wrong(command: &engine::command::Content) -> Result<(), engine::refusal::Refusal> {
    let mut work = engine::store::Work::begin(loop {}, loop {}).await?;
    drop(engine::plan::Plan::build(&mut work, loop {}, command, 5).await);
    Ok(())
}
