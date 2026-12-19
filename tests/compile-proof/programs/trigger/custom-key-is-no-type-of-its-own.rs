// expect: E0616 field `custom` of struct
// A claim's custom key is a private field of the claim (ban 17, docs/ban.md), read only as text through `Claim::custom`: no type wraps
// the text.
pub fn wrong(claim: &trigger::claim::Claim) -> Option<String> {
    claim.custom.clone()
}
