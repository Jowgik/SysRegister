//! The token key's check of an app user's sign-in (ADR 0005:71, `serve::token`): an ID token of a trusted issuer, asked for the
//! device's key, from an allowed origin, signs in; each other check refuses with its own code, beside that good case, so no refusal
//! passes for the wrong reason (bar 5). The issuer signs with Ed25519 here, so the tests need no key file and no network; RS256 and
//! ES256 go through the same verifier lookup. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use contract::refusal::Refusal;
use contract::token::{SignIn, TokenKeyBody};
use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};
use serve::token::{IdToken, IssuerKey, SignedIn, TokenKey, issuer_keys, nonce_of};
use support::failure::Failure;

/// The wall's time, seconds since 1970.
const NOW: i64 = 1_800_000_000;
/// Ten minutes after it, when the good token expires.
const LATER: i64 = 1_800_000_600;
/// Ten seconds before it, when the good token became valid.
const EARLIER: i64 = 1_799_999_990;
/// Ten seconds after it.
const SOON: i64 = 1_800_000_010;
const ISSUER: &str = "https://issuer.example";
const DISCOVERY: &str = "https://issuer.example/.well-known/openid-configuration";
const AUDIENCE: &str = "app-client";
const ORIGIN: &str = "https://app.example";
const KID: &str = "k1";
const DEVICE: [u8; 32] = [3; 32];
const OTHER_DEVICE: [u8; 32] = [4; 32];

fn issuer_key() -> SigningKey {
    SigningKey::from_bytes(&[7; 32])
}

fn token_key(discovery: &str) -> Result<TokenKey, Refusal> {
    let body = TokenKeyBody {
        publishable: base::id::issue().to_string(),
        origins: vec![String::from(ORIGIN)],
        issuers: vec![contract::token::IssuerBody { issuer: String::from(ISSUER), discovery: String::from(discovery), audience: String::from(AUDIENCE) }],
        role: base::id::issue().to_string(),
    };
    TokenKey::of(body)
}

fn issuer_set() -> Result<Vec<IssuerKey>, Refusal> {
    let set = json!({"keys": [{"kty": "OKP", "crv": "Ed25519", "kid": KID, "x": URL_SAFE_NO_PAD.encode(issuer_key().verifying_key().to_bytes())}]});
    issuer_keys(set.to_string().as_bytes())
}

fn header() -> Value {
    json!({"alg": "EdDSA", "kid": KID, "typ": "JWT"})
}

fn claims() -> Value {
    json!({"iss": ISSUER, "sub": "user-1", "aud": AUDIENCE, "exp": LATER, "nbf": EARLIER, "nonce": nonce_of(&DEVICE)})
}

/// The compact JWS of `header` and `claims`, signed by `by`.
fn signed(header: &Value, claims: &Value, by: &SigningKey) -> String {
    let head = URL_SAFE_NO_PAD.encode(header.to_string());
    let body = URL_SAFE_NO_PAD.encode(claims.to_string());
    let signature = by.sign(format!("{head}.{body}").as_bytes());
    format!("{head}.{body}.{}", URL_SAFE_NO_PAD.encode(signature.to_bytes()))
}

/// `claims` with `field` set to `value`.
fn with(mut claims: Value, field: &str, value: Value) -> Value {
    if let Value::Object(fields) = &mut claims {
        let _before = fields.insert(String::from(field), value);
    }
    claims
}

/// The sign-in of `token` from `origin` for `device`, checked as the front checks it.
fn check(token: &str, origin: Option<&str>, device: &[u8; 32]) -> Result<SignedIn, Refusal> {
    let key = token_key(DISCOVERY)?;
    key.admits(origin)?;
    let trusted = key.trusted(IdToken::read(token)?)?;
    trusted.verified(&issuer_set()?, device, NOW)
}

fn refused(case: &'static str, outcome: Result<SignedIn, Refusal>, code: &str) -> Result<(), Failure> {
    match outcome {
        Err(refusal) if refusal.code() == code => Ok(()),
        other => Err(Failure::unequal(case, code, &other)),
    }
}

#[test]
fn correct_an_id_token_of_a_trusted_issuer_asked_for_the_device_signs_in() -> Result<(), Failure> {
    let signed_in = check(&signed(&header(), &claims(), &issuer_key()), Some(ORIGIN), &DEVICE)?;
    if signed_in.issuer() != ISSUER || signed_in.subject() != "user-1" || signed_in.device() != &DEVICE {
        return Err(Failure::unequal("the issuer, the subject and the device of the sign-in", &(ISSUER, "user-1", &DEVICE), &(signed_in.issuer(), signed_in.subject(), signed_in.device())));
    }
    Ok(())
}

#[test]
fn enforced_each_check_of_a_sign_in_refuses_with_its_own_code() -> Result<(), Failure> {
    let key = issuer_key();
    let good = signed(&header(), &claims(), &key);
    refused("no origin", check(&good, None, &DEVICE), "JG1801")?;
    refused("an origin the key does not allow", check(&good, Some("https://other.example"), &DEVICE), "JG1802")?;
    refused("two parts", check("e30.e30", Some(ORIGIN), &DEVICE), "JG1803")?;
    refused("HS256", check(&signed(&json!({"alg": "HS256", "kid": KID}), &claims(), &key), Some(ORIGIN), &DEVICE), "JG1804")?;
    refused("none", check(&signed(&json!({"alg": "none"}), &claims(), &key), Some(ORIGIN), &DEVICE), "JG1804")?;
    refused("another issuer", check(&signed(&header(), &with(claims(), "iss", json!("https://other.example")), &key), Some(ORIGIN), &DEVICE), "JG1805")?;
    refused("another audience", check(&signed(&header(), &with(claims(), "aud", json!(["other-client"])), &key), Some(ORIGIN), &DEVICE), "JG1806")?;
    refused("a key the set does not hold", check(&signed(&json!({"alg": "EdDSA", "kid": "k2"}), &claims(), &key), Some(ORIGIN), &DEVICE), "JG1808")?;
    refused("RS256 under an Ed25519 key", check(&signed(&json!({"alg": "RS256", "kid": KID}), &claims(), &key), Some(ORIGIN), &DEVICE), "JG1809")?;
    refused("signed by another key", check(&signed(&header(), &claims(), &SigningKey::from_bytes(&[8; 32])), Some(ORIGIN), &DEVICE), "JG1810")?;
    refused("expired", check(&signed(&header(), &with(claims(), "exp", json!(NOW)), &key), Some(ORIGIN), &DEVICE), "JG1811")?;
    refused("not yet valid", check(&signed(&header(), &with(claims(), "nbf", json!(SOON)), &key), Some(ORIGIN), &DEVICE), "JG1812")?;
    refused("asked for another device", check(&good, Some(ORIGIN), &OTHER_DEVICE), "JG1813")?;
    refused("no subject", check(&signed(&header(), &with(claims(), "sub", json!("")), &key), Some(ORIGIN), &DEVICE), "JG1814")?;
    Ok(())
}

#[test]
fn enforced_a_key_set_an_issuer_and_a_device_key_are_read_or_refused() -> Result<(), Failure> {
    match issuer_keys(b"{\"keys\": [{\"kty\": \"RSA\", \"kid\": \"k1\"}]}") {
        Err(refusal) if refusal.code() == "JG1807" => {}
        other => return Err(Failure::unequal("an RSA key with no modulus", "JG1807", &other)),
    }
    match token_key("http://issuer.example/.well-known/openid-configuration") {
        Err(refusal) if refusal.code() == "JG1816" => {}
        other => return Err(Failure::unequal("a discovery address over http", "JG1816", &other)),
    }
    let short = json!({"publishable": base::id::issue().to_string(), "token": "e30.e30.e30", "public": base64::engine::general_purpose::STANDARD.encode([3_u8; 31])});
    match SignIn::parse(short.to_string().as_bytes()) {
        Err(refusal) if refusal.code() == "JG1815" => Ok(()),
        other => Err(Failure::unequal("a device key of 31 bytes", "JG1815", &other)),
    }
}
