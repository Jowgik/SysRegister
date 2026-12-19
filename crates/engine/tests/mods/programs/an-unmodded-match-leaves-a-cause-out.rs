// expect: E0004 non-exhaustive patterns
// The judge's cause of a mod is a rule of the kinds or a cause of the mod's own: a match that leaves the mod's own out is refused.
pub fn wrong(cause: engine::kind_rules::judge::Unmodded) -> &'static str {
    match cause {
        engine::kind_rules::judge::Unmodded::Rule(_) => "rule",
    }
}
