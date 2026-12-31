//! Adversarial (2026-11-14): a custom key the text column cannot hold is refused before the store.

use base::id;
use base::refusal::Refusal as UnitRefusal;
use support::failure::Failure;
use trigger::claim::{Custom, Named, Received};
use trigger::refusal::Refusal;

#[test]
fn a_custom_key_holding_nul_is_refused_before_the_store() -> Result<(), Failure> {
    let origin = id::issue();
    let named_id = id::issue();
    // "a\0b" shows characters, so the NUL reaches the text column's check (TextHoldsNul, JG214); "\0" alone shows nothing,
    // so `Custom::checked` refuses it as blank (CustomKeyBlank, JG401) before the column is asked.
    let cases = [("a\0b", Refusal::Unit(UnitRefusal::TextHoldsNul), "JG214"), ("\0", Refusal::CustomKeyBlank, "JG401")];
    for (key, refused, code) in cases {
        match Received::restored(origin, |_named: Named| named_id, [0_u8; 32], Custom::Key(key.to_owned()), id::issue(), &[0_u8; 64]) {
            Err(got) if got == refused => {
                if got.code() != code {
                    return Err(Failure::unequal("the refusal's code", code, got.code()).within(key));
                }
            }
            Err(got) => return Err(Failure::unrefused(&refused, &got).within(key)),
            Ok(claim) => return Err(Failure::unrefused(&refused, &claim).within(key)),
        }
    }
    Ok(())
}
