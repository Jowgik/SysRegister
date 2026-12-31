//! A password as a login types it.

use zeroize::Zeroizing;

/// The password as a login types it: its bytes as 64 hexadecimal digits, which a connection's address holds as they are. The digits of
/// each byte are wiped once they are taken in, as the whole text is when it is dropped.
#[must_use]
pub fn typed(password: &Zeroizing<[u8; 32]>) -> Zeroizing<String> {
    let mut text = Zeroizing::new(String::with_capacity(64));
    for byte in password.iter() {
        text.push_str(&Zeroizing::new(format!("{byte:02x}")));
    }
    text
}
