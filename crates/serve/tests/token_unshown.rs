//! An app user's ID token is shown by no `Debug` of the token key's check (docs/defects.md row 128; design.md section 10): not as text,
//! not as the bytes its signature signs, not as its signature, and neither its subject nor its nonce. Each shown form names the issuer,
//! so none passes by showing nothing. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use contract::token::{IssuerBody, TokenKeyBody};
use ed25519_dalek::{Signer, SigningKey};
use serde_json::json;
use serve::token::{IdToken, TokenKey, issuer_keys, nonce_of};
use support::failure::Failure;

/// The wall's time, seconds since 1970, and ten minutes after it, when the token expires.
const NOW: i64 = 1_800_000_000;
const LATER: i64 = 1_800_000_600;
const ISSUER: &str = "https://issuer.example";
const DISCOVERY: &str = "https://issuer.example/.well-known/openid-configuration";
const AUDIENCE: &str = "app-client";
const SUBJECT: &str = "alice-at-the-issuer";
const KID: &str = "k1";
const DEVICE: [u8; 32] = [3; 32];

/// The issuer's signing key.
fn issuer_key() -> SigningKey {
    SigningKey::from_bytes(&[7; 32])
}

/// What no shown form may hold: a name for each, and its text as a `Debug` would print it.
struct Hidden {
    token: String,
    parts: Vec<(&'static str, String)>,
}

/// The ID token of `SUBJECT` for `DEVICE`, with each part of it no `Debug` may show.
fn hidden() -> Hidden {
    let nonce = nonce_of(&DEVICE);
    let head = URL_SAFE_NO_PAD.encode(json!({"alg": "EdDSA", "kid": KID}).to_string());
    let body = URL_SAFE_NO_PAD.encode(json!({"iss": ISSUER, "sub": SUBJECT, "aud": AUDIENCE, "exp": LATER, "nonce": nonce}).to_string());
    let signed = format!("{head}.{body}");
    let signature = issuer_key().sign(signed.as_bytes()).to_bytes();
    let sealed = URL_SAFE_NO_PAD.encode(signature);
    let parts = vec![
        ("the header", head),
        ("the claims", body),
        ("the signature", sealed.clone()),
        ("the signature's bytes", format!("{:?}", signature.to_vec())),
        ("the signed bytes", format!("{:?}", signed.as_bytes())),
        ("the subject", String::from(SUBJECT)),
        ("the nonce", nonce),
    ];
    Hidden { token: format!("{signed}.{sealed}"), parts }
}

/// `shown` names the issuer and holds no hidden part.
fn unshown(what: &str, shown: &str, hidden: &Hidden) -> Result<(), Failure> {
    if !shown.contains(ISSUER) {
        return Err(Failure::missing("name of the issuer", shown).within(what));
    }
    for (name, part) in &hidden.parts {
        if shown.contains(part.as_str()) {
            return Err(Failure::unequal(name, "unshown", "shown").within(what));
        }
    }
    Ok(())
}

/// The token as read, the token of a trusted issuer and the sign-in that held each show the issuer and nothing of the token.
#[test]
fn private_no_debug_of_a_sign_in_shows_the_id_token() -> Result<(), Failure> {
    let hidden = hidden();
    let key = TokenKey::of(TokenKeyBody {
        publishable: base::id::issue().to_string(),
        origins: vec![String::from("https://app.example")],
        issuers: vec![IssuerBody { issuer: String::from(ISSUER), discovery: String::from(DISCOVERY), audience: String::from(AUDIENCE) }],
        role: base::id::issue().to_string(),
    })?;
    let set = json!({"keys": [{"kty": "OKP", "crv": "Ed25519", "kid": KID, "x": URL_SAFE_NO_PAD.encode(issuer_key().verifying_key().to_bytes())}]});
    let keys = issuer_keys(set.to_string().as_bytes())?;

    let read = IdToken::read(&hidden.token)?;
    unshown("the token as read", &format!("{read:?}"), &hidden)?;
    let trusted = key.trusted(read)?;
    unshown("the trusted token", &format!("{trusted:?}"), &hidden)?;
    let signed_in = trusted.verified(&keys, &DEVICE, NOW)?;
    if signed_in.token() != hidden.token || signed_in.subject() != SUBJECT {
        return Err(Failure::unequal("the token and the subject the sign-in was made from", &(true, true), &(signed_in.token() == hidden.token, signed_in.subject() == SUBJECT)));
    }
    unshown("the sign-in", &format!("{signed_in:?}"), &hidden)
}
