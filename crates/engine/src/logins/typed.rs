//! A password as a login types it.

use std::fmt::Write as _;
use zeroize::Zeroizing;

/// The password as a login types it: its bytes as 64 hexadecimal digits, which a connection's address holds as they are.
#[must_use]
pub fn typed(password: &Zeroizing<[u8; 32]>) -> Zeroizing<String> {
    let mut text = Zeroizing::new(String::with_capacity(64));
    for byte in password.iter() {
        let _written = write!(text, "{byte:02x}");
    }
    text
}
