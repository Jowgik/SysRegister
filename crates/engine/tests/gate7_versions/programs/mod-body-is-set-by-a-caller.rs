// expect: E0616 is private
// A mod is never changed once made: its body has no setter and its field is private, so a mod a wall took is the one it was made as.
pub fn wrong(modded: &mut unit::mods::Mod<unit::transactions::Transaction>, body: unit::transactions::Transaction) {
    modded.body = body;
}
