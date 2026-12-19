// expect: E0616 field `body` of struct
// Ban 17: a transaction's reason is a private field of the transaction's header, read only through its accessor; no type wraps it.
pub fn wrong<C>(header: &transaction::Header<C>) -> &str {
    &header.body.reason
}
