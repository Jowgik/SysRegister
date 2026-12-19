// expect: compiles
// A trigger names its agent, action, origin and key by the unit's own `base::id::Uuid` (ban 17, docs/ban.md): each id a claim names is
// that type, never a wrapper that renames it.
pub fn right(claim: &trigger::claim::Claim) -> [base::id::Uuid; 4] {
    [claim.agent(), claim.action(), claim.origin(), claim.id()]
}
