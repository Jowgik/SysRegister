//! Adversarial (2026-11-14): a custom key the text column cannot hold is refused before the store.

use base::id;
use base::refusal::Refusal as UnitRefusal;
use trigger::claim::{Custom, Named, Received};
use trigger::refusal::Refusal;

#[test]
fn a_custom_key_holding_nul_is_refused_before_the_store() -> Result<(), String> {
    let origin = id::issue();
    let named_id = id::issue();
    // "a\0b" shows characters, so the NUL reaches the text column's check (TextHoldsNul, JG214); "\0" alone shows nothing,
    // so `Custom::checked` refuses it as blank (CustomKeyBlank, JG401) before the column is asked.
    let cases = [("a\0b", Refusal::Unit(UnitRefusal::TextHoldsNul), "JG214"), ("\0", Refusal::CustomKeyBlank, "JG401")];
    for (key, refused, code) in cases {
        match Received::restored(origin, |_named: Named| named_id, [0_u8; 32], Custom::Key(key.to_owned()), id::issue(), &[0_u8; 64]) {
            Err(got) if got == refused => {
                if got.code() != code {
                    return Err(format!("custom key {key:?} refused {got:?}, whose code is {}, not {code}", got.code()));
                }
            }
            Err(got) => return Err(format!("custom key {key:?} refused {got:?} ({}), not {refused:?} ({code})", got.code())),
            Ok(claim) => {
                return Err(format!("custom key {key:?} admitted ({claim:?}): a text column refuses NUL at the insert"));
            }
        }
    }
    Ok(())
}
