//! The secret is shown once: in the reply of the creation that made the key, in its documented layout, and in no read after it.

use crate::harness::{Server, place_read};
use crate::product::Product;
use serve::keys::{SECRET_PREFIX, Secret};
use support::failure::Failure;

/// The characters the base64url, without padding, of 80 bytes takes.
const ENCODED: usize = 107;

/// The letters after a key's environment prefix.
const LETTERS: usize = 24;

/// The secret of each key is in the creation's reply once, as `sreg_secret_` and the base64url of the seed, the wall, the origin and the
/// key id; it names the project wall and the key the reply names; the key's name shows its environment; and the two keys differ.
#[test]
fn correct_the_secret_is_in_the_creation_reply_once_in_its_layout() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Product::keyed(&server, &["sandbox", "production"])?;
    let reply = made.ordered.to_string();
    let mut held = Vec::new();
    for (which, prefix) in [("sandbox", "sreg_key_test_"), ("production", "sreg_key_prod_")] {
        let text = made.secret(which)?;
        let secret = Secret::parse(&text)?;
        let shown_key = made.key(which)?;
        let named = |field: &'static str| shown_key.get(field).and_then(serde_json::Value::as_str).map(String::from).ok_or_else(|| Failure::missing(field, which));
        if !text.starts_with(SECRET_PREFIX) || text.len() != SECRET_PREFIX.len().checked_add(ENCODED).ok_or_else(|| Failure::overflow("a secret's length"))? {
            return Err(Failure::unequal("the prefix of a secret and the characters after it", &(SECRET_PREFIX, ENCODED), &text.len()).within(which));
        }
        if secret.wall() != made.project || secret.key().to_string() != named("key")? || named("environment")? != which {
            return Err(Failure::unequal("the project wall of a secret, with the key the reply names", &made.project, &(secret.wall(), secret.key())).within(which));
        }
        let name = named("key_name")?;
        if !name.starts_with(prefix) || name.len() != prefix.len().checked_add(LETTERS).ok_or_else(|| Failure::overflow("a name's length"))? {
            return Err(Failure::unequal("the prefix of a key's name and the letters after it", &(prefix, LETTERS), &name).within(which));
        }
        let times = reply.matches(text.as_str()).count();
        if times != 1 {
            return Err(Failure::unequal("the times a secret is in the creation's reply", &1, &times).within(which));
        }
        held.push(text);
    }
    if held.len() != 2 || held.first() == held.get(1) {
        return Err(Failure::unequal("the secrets", "two different ones", &held.len()));
    }
    Ok(())
}

/// No read after the creation shows a secret, nor the part of it that is the seed and the ids: the place of each key, the organization's
/// products, the platform wall's place and the contract.
#[test]
fn correct_no_later_read_shows_the_secret() -> Result<(), Failure> {
    let server = Server::start()?;
    let made = Product::keyed(&server, &["sandbox", "production"])?;
    let mut reads = vec![
        ("the platform wall", server.send("GET", "/v1/platform", None, None)?),
        ("the contract", server.send("GET", "/v1/contract", None, None)?),
        ("the organization's products", server.platform("GET", &format!("/v1/platform/products?organization={}", made.started.organization), None)?),
    ];
    let mut texts = Vec::new();
    for which in ["sandbox", "production"] {
        let text = made.secret(which)?;
        let secret = Secret::parse(&text)?;
        reads.push(("the key's place", place_read(&server, &secret, &secret)?));
        texts.push(text);
    }
    for text in &texts {
        let encoded = text.strip_prefix(SECRET_PREFIX).ok_or_else(|| Failure::missing("prefix of a secret", SECRET_PREFIX))?;
        for (what, read) in &reads {
            let body = read.body.to_string();
            if read.status != 200 || body.contains(encoded) || body.contains(SECRET_PREFIX) {
                return Err(Failure::unequal("a read after the creation", "a 200 that shows no secret", read).within(what));
            }
        }
    }
    Ok(())
}
