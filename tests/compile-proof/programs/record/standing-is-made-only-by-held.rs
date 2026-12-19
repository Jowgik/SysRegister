// expect: E0599 no associated function or constant named `new` found for struct `Standing` in the current scope
// Adversarial (2026-11-14): the starts are held by wall and unit only by `Start::held`: no caller files a start under another
// unit's key.
pub fn wrong(start: record::start::Start, wall: base::id::Uuid, unit: base::id::Uuid) -> record::start::Standing {
    let mut forged = record::start::Standing::new();
    let _replaced = forged.insert((wall, unit), start);
    forged
}
