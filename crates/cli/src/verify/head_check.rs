//! Checks a signed head.

use crate::Failure;
use crate::verify::files::{published, sealer};
use crate::verify::shown_head::shown;
use serde_json::{Value, json};

/// `verify head`: the head in the file `head` held to the sealer's key in the file `sealer_file`.
///
/// # Errors
/// As `sealer` and `published`.
pub fn head(sealer_file: &str, head: &str) -> Result<Value, Failure> {
    let published = published(&sealer(sealer_file)?, head)?;
    Ok(json!({"check": "head", "published": shown(&published)}))
}
