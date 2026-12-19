//! The publishable key is in the creation's reply once, in the secret's layout under its own prefix, and signs as no developer.

use crate::harness::{Server, shown};
use crate::product::Product;
use serve::keys::{KeyKind, PUBLISHABLE_PREFIX, SECRET_PREFIX, Secret};

/// The characters the base64url, without padding, of 80 bytes takes.
const ENCODED: usize = 107;

/// Each environment has a publishable key in the creation's reply once, as `jk_publishable_` and 107 characters, naming the project wall
/// and the key the reply names; the two differ from each other and from both secrets.
#[test]
fn correct_the_publishable_key_is_in_the_creation_reply_once_in_the_secrets_layout() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let reply = made.created.body.to_string();
    let mut held = vec![made.secret("sandbox")?, made.secret("production")?];
    for which in ["sandbox", "production"] {
        let each = made.created.object("keys", "the product made")?.get("publishable").and_then(|both| both.get(which)).ok_or_else(|| format!("no publishable {which} key"))?;
        let text = each.get("publishable").and_then(serde_json::Value::as_str).map(String::from).ok_or_else(|| format!("no text of the publishable {which} key"))?;
        if !text.starts_with(PUBLISHABLE_PREFIX) || text.len() != PUBLISHABLE_PREFIX.len().saturating_add(ENCODED) || each.get("environment").and_then(serde_json::Value::as_str) != Some(which) {
            return Err(format!("the publishable {which} key: want {PUBLISHABLE_PREFIX} and {ENCODED} characters of its environment, got {each}"));
        }
        let key = Secret::parse_as(&text, KeyKind::Publishable).map_err(shown)?;
        if key.wall() != made.project || key.kind() != KeyKind::Publishable || reply.matches(text.as_str()).count() != 1 {
            return Err(format!("the publishable {which} key: want the project wall {} and one place in the reply", made.project));
        }
        held.push(text);
    }
    let mut distinct = held.clone();
    distinct.sort();
    distinct.dedup();
    if distinct.len() != 4 {
        return Err(String::from("want two secrets and two publishable keys, all different"));
    }
    Ok(())
}

/// A publishable key is read as no secret and a secret as no publishable key: a browser's key cannot sign as the developer.
#[test]
fn enforced_a_publishable_key_is_never_read_as_a_secret() -> Result<(), String> {
    let server = Server::start()?;
    let made = Product::created(&server)?;
    let secret = made.secret("sandbox")?;
    let text = made.created.object("keys", "the product made")?.get("publishable").and_then(|both| both.get("sandbox")).and_then(|each| each.get("publishable")).and_then(serde_json::Value::as_str).map(String::from).ok_or_else(|| String::from("no publishable key"))?;
    let swapped = [Secret::parse(&text).is_err(), Secret::parse_as(&secret, KeyKind::Publishable).is_err(), text.starts_with(SECRET_PREFIX)];
    if swapped == [true, true, false] { Ok(()) } else { Err(format!("want each kind refused as the other and the prefixes apart, got {swapped:?}")) }
}
