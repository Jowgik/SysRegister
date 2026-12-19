//! The secret is shown once: in the reply of the creation that made the key, in its documented layout, and in no read after it.

use crate::harness::{Server, place_read, shown};
use crate::product::Product;
use serve::keys::{SECRET_PREFIX, Secret};

/// The characters the base64url, without padding, of 80 bytes takes.
const ENCODED: usize = 107;

/// The letters after a key's environment prefix.
const LETTERS: usize = 24;

/// The secret of each key is in the creation's reply once, as `sreg_secret_` and the base64url of the seed, the wall, the origin and the
/// key id; it names the project wall and the key the reply names; the key's name shows its environment; and the two keys differ.
#[test]
fn correct_the_secret_is_in_the_creation_reply_once_in_its_layout() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let reply = made.created.body.to_string();
    let mut held = Vec::new();
    for (which, prefix) in [("sandbox", "sreg_key_test_"), ("production", "sreg_key_prod_")] {
        let text = made.secret(which)?;
        let secret = Secret::parse(&text).map_err(shown)?;
        let shown_key = made.key(which)?;
        let named = |field: &str| shown_key.get(field).and_then(serde_json::Value::as_str).map(String::from).ok_or_else(|| format!("no {field} of the {which} key"));
        if !text.starts_with(SECRET_PREFIX) || text.len() != SECRET_PREFIX.len().saturating_add(ENCODED) {
            return Err(format!("the {which} secret: want sreg_secret_ and {ENCODED} base64url characters, got {} characters", text.len()));
        }
        if secret.wall() != made.project || secret.key().to_string() != named("key")? || named("environment")? != which {
            return Err(format!("the {which} secret: want the project wall {} and the key the reply names, got wall {} key {}", made.project, secret.wall(), secret.key()));
        }
        let name = named("name")?;
        if !name.starts_with(prefix) || name.len() != prefix.len().saturating_add(LETTERS) {
            return Err(format!("the {which} key's name: want {prefix} and {LETTERS} letters, got {name}"));
        }
        if reply.matches(text.as_str()).count() != 1 {
            return Err(format!("the {which} secret: want it once in the creation's reply"));
        }
        held.push(text);
    }
    if held.len() != 2 || held.first() == held.get(1) {
        return Err(String::from("want two different secrets"));
    }
    Ok(())
}

/// No read after the creation shows a secret, nor the part of it that is the seed and the ids: the place of each key, the organization's
/// products, the platform wall's place and the contract.
#[test]
fn correct_no_later_read_shows_the_secret() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let mut reads = vec![
        ("the platform wall", server.send("GET", "/v1/platform", None, None)?),
        ("the contract", server.send("GET", "/v1/contract", None, None)?),
        ("the organization's products", server.platform("GET", &format!("/v1/platform/products?organization={}", made.started.organization), None)?),
    ];
    let mut texts = Vec::new();
    for which in ["sandbox", "production"] {
        let text = made.secret(which)?;
        let secret = Secret::parse(&text).map_err(shown)?;
        reads.push(("the key's place", place_read(&server, &secret, &secret)?));
        texts.push(text);
    }
    for text in &texts {
        let encoded = text.strip_prefix(SECRET_PREFIX).ok_or_else(|| String::from("a secret without its prefix"))?;
        for (what, read) in &reads {
            let body = read.body.to_string();
            if read.status != 200 || body.contains(encoded) || body.contains(SECRET_PREFIX) {
                return Err(format!("{what}: want a 200 that shows no secret, got {read:?}"));
            }
        }
    }
    Ok(())
}
