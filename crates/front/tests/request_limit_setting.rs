//! A malformed limit of requests a second stops the front with a refusal of its own that names the setting, before it reads a setting it
//! cannot run without (founder, 2026-12-30: "no number. a dev can setup if needed. but we don't give."): no value stands in for it. Tests
//! use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use serve::Setting;
use std::process::Command;
use support::failure::Failure;

#[test]
fn enforced_a_malformed_request_limit_stops_the_front_naming_its_setting() -> Result<(), Failure> {
    for setting in [Setting::SandboxRequests, Setting::LiveRequests] {
        for (value, refusal) in [("0", "NotARequestLimit("), ("-1", "NotARequestLimit("), ("many", "NotARequestLimit("), ("", "Empty(")] {
            let ended = Command::new(env!("CARGO_BIN_EXE_sreg-front"))
                .env_remove(Setting::SandboxRequests.name())
                .env_remove(Setting::LiveRequests.name())
                .env(setting.name(), value)
                .output()?;
            let told = std::str::from_utf8(&ended.stderr)?;
            let wanted = format!("{refusal}{}", setting.name());
            if ended.status.success() || !told.contains(&wanted) {
                return Err(Failure::unequal("the front's refusal", &wanted, &told).within(value));
            }
        }
    }
    Ok(())
}
