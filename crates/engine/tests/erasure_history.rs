//! A historical erasure body without confirmations replays as written; today's live erasure still requires confirmations.
//! No assert macro (clippy.toml).

use engine::body::ErasureBody;
use support::failure::Failure;

#[test]
fn enforced_a_historical_erasure_body_without_confirmations_replays() -> Result<(), Failure> {
    let without: ErasureBody = serde_json::from_str(r#"{"unit":"u","facts":["f"]}"#).map_err(|_wrong| Failure::missing("a historical erasure body", &"shape"))?;
    let _replayed = without.erasure_replayed()?;
    Ok(())
}
