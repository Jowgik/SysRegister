//! The hash a wall operation's proof signs (contract 16; defects.md row 116), made by the contract crate's own `Asked::request`
//! (crates/contract/src/wire.rs), held to the eight digests the TypeScript and Python SDKs pin (sdk/typescript/test/ops-proof.test.ts,
//! `sdk/python/tests/test_ops_proof.py`). The SDKs' digests were computed by a Python transcription of the leaf; this test makes them with
//! the engine's code, so the pinned values are the engine's bytes and not only a copy's. The cases are the SDKs' own: the same wall,
//! targets and bodies. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base::id::Uuid;
use contract::wire::Asked;
use support::failure::Failure;

/// The SDKs' wall, 01950000-0000-7000-8000-000000000001.
const WALL: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0001);

/// The SDKs' subject, 01950000-0000-7000-8000-000000000002, the id the verify body names.
const SUBJECT: Uuid = Uuid::from_u128(0x0195_0000_0000_7000_8000_0000_0000_0002);

/// One operations request: what it asks, its method, its exact target, its body's exact text and the digest the SDKs pin for it.
struct Case {
    asked: Asked,
    method: &'static str,
    target: String,
    body: String,
    digest: &'static str,
}

/// The eight cases of the SDKs, in their order.
fn cases() -> Vec<Case> {
    let base = format!("/v1/walls/{WALL}");
    let filtered = format!("{base}/acts?agent={SUBJECT}&code=JG1213&from=2026-12-01T00%3A00%3A00Z&to=2026-12-31T23%3A59%3A59Z");
    vec![
        Case {
            asked: Asked::Acts,
            method: "GET",
            target: format!("{base}/acts"),
            body: String::new(),
            digest: "4980f6ba82d5c6d9dd85d230b2cfae4bc99e14910fb9c381516e690bf85756ac",
        },
        Case { asked: Asked::Acts, method: "GET", target: filtered, body: String::new(), digest: "588f0de30141684386aafeaf9f6eee371cabca312e6cfa98e112a5bd348c40bc" },
        Case {
            asked: Asked::Webhooks,
            method: "GET",
            target: format!("{base}/webhooks"),
            body: String::new(),
            digest: "832138bb22f9d30836d4f53070f952c10474460cacac061b883ac4cad2c6c236",
        },
        Case {
            asked: Asked::Webhooks,
            method: "POST",
            target: format!("{base}/webhooks"),
            body: String::from(r#"{"url":"https://example.com/hook"}"#),
            digest: "f072dc4b6d13097473eb9adcd2f96427e7cc6698e2bc791c2e8006983281e042",
        },
        Case {
            asked: Asked::ReadinessRuns,
            method: "GET",
            target: format!("{base}/readiness-runs"),
            body: String::new(),
            digest: "6a9aad9c9518c1c01a3ee624c6289c31cf3f78fc33132e8a637dab5ccf7e89f1",
        },
        Case {
            asked: Asked::ReadinessRuns,
            method: "POST",
            target: format!("{base}/readiness-runs"),
            body: String::from(r#"{"version":1}"#),
            digest: "d3e56870200a308856d3900fa5b770ec8d0f5c7d29b066560d42c01828c92a78",
        },
        Case {
            asked: Asked::Exports,
            method: "POST",
            target: format!("{base}/exports"),
            body: String::from("{}"),
            digest: "2d2eac5ecb3fd0f9602d9e5d8065355952890147a75b6227c3ede02bf44fd7b3",
        },
        Case {
            asked: Asked::Verify,
            method: "POST",
            target: format!("{base}/verify"),
            body: format!(r#"{{"kind":"act","id":"{SUBJECT}"}}"#),
            digest: "bd7bb9f21f78459fa2548447b356bfdf0d5dcffb16428fb84663b7ab0c367e81",
        },
    ]
}

/// The lower-case hex of `bytes`, as the SDKs write a digest.
fn hex(bytes: &[u8]) -> String {
    let pairs: Vec<String> = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    pairs.concat()
}

/// Each of the eight cases hashes, by `Asked::request`, to the digest the SDKs pin; every case that differs is named.
#[test]
fn correct_asked_request_makes_the_eight_digests_the_sdks_pin() -> Result<(), Failure> {
    let mut differing = Vec::new();
    for each in cases() {
        let made = hex(&each.asked.request(WALL, each.method, &each.target, each.body.as_bytes())?);
        if made != each.digest {
            differing.push(Failure::unequal("the digest the SDKs pin", each.digest, &made).within(&(each.method, &each.target, &each.body)));
        }
    }
    if differing.is_empty() { Ok(()) } else { Err(Failure::unequal("the cases that differ", &[(); 0], &differing)) }
}
