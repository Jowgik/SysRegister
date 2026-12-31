//! The engine's operation identity: one origin and one caller key text, independent of any trigger or framework call id.

use base::id::{self, Uuid};
use support::failure::{Failure, same};
use trigger::claim::{Custom, OperationKey};
use trigger::refusal::Refusal;

/// One operation identity equals another across retries of its key and differs by origin or text; no trigger id or call id
/// is part of it.
#[test]
fn correct_an_operation_identity_is_its_origin_and_text_not_a_trigger_id() -> Result<(), Failure> {
    let origin = id::issue();
    let key = OperationKey::new(origin, "transfer-42")?;
    let again = OperationKey::new(origin, "transfer-42")?;
    let other_origin = OperationKey::new(id::issue(), "transfer-42")?;
    let other_text = OperationKey::new(origin, "transfer-43")?;
    same("the operation identity across retries", &key, &again)?;
    if key == other_origin || key == other_text {
        return Err(Failure::unequal("another origin or another text is another operation", &"a different identity", &(&other_origin, &other_text)));
    }
    same("the origin of the identity", &key.origin(), &origin)?;
    same("the text of the identity", &key.text(), &"transfer-42")
}

/// The carried custom key becomes the typed identity at one door, and an absent key is no identity.
#[test]
fn correct_the_signed_carrier_becomes_the_typed_identity_at_one_door() -> Result<(), Failure> {
    let origin = id::issue();
    same("an absent key", &OperationKey::of(origin, &Custom::Absent)?, &None)?;
    same("a signed key", &OperationKey::of(origin, &Custom::Key(String::from("pay-once")))?, &Some(OperationKey::new(origin, "pay-once")?))
}

/// The one check refuses an empty key, a blank key and a key longer than the limit.
#[test]
fn correct_the_operation_key_refuses_empty_blank_and_overlong_text() -> Result<(), Failure> {
    let origin: Uuid = id::issue();
    same("an empty key", &OperationKey::new(origin, ""), &Err(Refusal::CustomKeyLength))?;
    same("a blank key", &OperationKey::new(origin, "   "), &Err(Refusal::CustomKeyBlank))?;
    let overlong = "k".repeat(usize::from(trigger::claim::CUSTOM_LONGEST).checked_add(1).ok_or_else(|| Failure::overflow("one past the custom key limit"))?);
    same("an overlong key", &OperationKey::new(origin, &overlong), &Err(Refusal::CustomKeyLength))
}
