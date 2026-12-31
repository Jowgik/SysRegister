// Planted conditions that take a value and drop its failure (ban 21), each beside a shape that must pass. Read by syn, never built.
fn planted() {
    if let Ok(held) = read() {}
    if let Ok(_) = read() && ready() {}
    if ready() && let Result::Ok(held) = read() {}
    if let &Ok(held) = &read() {}
    while let Ok(held) = read() {}
    if let Ok(held) = read() {} else if let Ok(other) = read() {}
    select!(if let Ok(held) = read() {});
    select!(while let Ok(held) = read() {});
}
macro_rules! makes {
    ($read:expr) => { if let Ok(held) = $read {} };
}
fn allowed() -> Result<(), Refusal> {
    let Ok(held) = read() else { return Err(Refusal::Unread) };
    if let Ok(held) = read() {} else {}
    if let Some(held) = read() {}
    while let Some(held) = next() {}
    if let Err(why) = read() {}
    match read() { Ok(held) => {}, Err(why) => {} }
    select!(if let Ok(held) = read() {} else {});
    select!(if let Some(held) = Ok(next()) {});
    select!(match read() { Ok(held) if ready() => {}, Err(why) => {} });
    Ok(())
}
