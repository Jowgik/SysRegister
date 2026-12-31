//! A line the sealer tells the host, in its one form.

use super::untold::Untold;
use base::id;
use contract::wire::{self, Environment};
use seal::head::SignedHead;

/// The start of the line the sealer writes once it seals, before its interval.
const STARTED_HEAD: &str = "sealing sandbox and live walls every ";
/// The end of the line the sealer writes once it seals, after its interval.
const STARTED_TAIL: &str = " ms";
/// The start of the line that reports the bytes the head store uploaded, before their number.
const UPLOADED_HEAD: &str = "head store uploaded bytes ";
/// The start of the line that tells one signed head, before its environment.
const SEALED_HEAD: &str = "signed head ";
/// The name of the sandbox database's walls in a signed head's line.
const SANDBOX: &str = "sandbox";
/// The name of the live database's walls in a signed head's line.
const LIVE: &str = "live";

/// A line the sealer writes on its standard output, which the host agent that started it reads (`control::instance`): the one home of
/// the lines' form, written by `line` and read by `parse`. The sealer never appends to the usage ledger; the host agent appends what it
/// is told, for the product it started the sealer for (founder, 2026-12-16: "keep them as separate count").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    /// The sealer seals, one pass every this many milliseconds.
    Started(u128),
    /// The body bytes the head store uploaded since the last such line (`S3Heads::drained_uploads`), never none.
    Uploaded(u64),
    /// A head the head store took, with its signature, and the environment its wall is in (ADR 0014: "After the sealer signs the wall's
    /// head for the batch, the host delivers"). The host trusts it only once the sealer's key checked it (`SignedHead::published`).
    Sealed(Environment, SignedHead),
}

impl Told {
    /// The line, without its end of line.
    #[must_use]
    pub fn line(&self) -> String {
        match self {
            Self::Started(milliseconds) => format!("{STARTED_HEAD}{milliseconds}{STARTED_TAIL}"),
            Self::Uploaded(bytes) => format!("{UPLOADED_HEAD}{bytes}"),
            Self::Sealed(environment, signed) => {
                let named = match environment {
                    Environment::Sandbox => SANDBOX,
                    Environment::Live => LIVE,
                };
                let head = signed.head();
                format!("{SEALED_HEAD}{named} {} {} {} {}", head.wall(), head.sequence(), wire::base64(&head.head()), wire::base64(&signed.signature()))
            }
        }
    }

    /// The `Told` one line's bytes write, its end of line included: a line cut off before its end is no `Told`.
    ///
    /// # Errors
    /// `NotText` when the bytes are no UTF-8; `Unknown` for a line of no form `line` writes, or one with no end of line; `NotANumber`
    /// when its number is no whole number; `NotAHead` for a signed head's line that holds no signed head.
    pub fn parse(bytes: &[u8]) -> Result<Self, Untold> {
        let text = std::str::from_utf8(bytes).map_err(Untold::NotText)?;
        let text = text.strip_suffix('\n').ok_or(Untold::Unknown)?;
        if let Some(number) = text.strip_prefix(UPLOADED_HEAD) {
            return number.parse().map(Self::Uploaded).map_err(Untold::NotANumber);
        }
        if let Some(head) = text.strip_prefix(SEALED_HEAD) {
            return sealed(head);
        }
        let number = text.strip_prefix(STARTED_HEAD).and_then(|rest| rest.strip_suffix(STARTED_TAIL)).ok_or(Untold::Unknown)?;
        number.parse().map(Self::Started).map_err(Untold::NotANumber)
    }
}

/// The signed head `text` holds: its environment, its wall, its number, its bytes and its signature, one space between each.
fn sealed(text: &str) -> Result<Told, Untold> {
    let words: Vec<&str> = text.split(' ').collect();
    let [environment, wall, number, head, signature] = words.as_slice() else { return Err(Untold::NotAHead) };
    let environment = if *environment == SANDBOX {
        Environment::Sandbox
    } else if *environment == LIVE {
        Environment::Live
    } else {
        return Err(Untold::NotAHead);
    };
    let wall = id::parse(wall).map_err(|_no_id| Untold::NotAHead)?;
    let number = number.parse().map_err(Untold::NotANumber)?;
    let head = wire::bytes(head).map_err(|_not_bytes| Untold::NotAHead)?;
    let signature = wire::bytes(signature).map_err(|_not_bytes| Untold::NotAHead)?;
    Ok(Told::Sealed(environment, SignedHead::parse(wall, number, &head, &signature).map_err(|_no_head| Untold::NotAHead)?))
}
