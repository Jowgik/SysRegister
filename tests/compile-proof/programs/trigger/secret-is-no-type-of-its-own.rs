// expect: E0616 field `secret` of struct
// An origin's secret is a private field of its key (ban 17, docs/ban.md): no type wraps the bytes, and no caller reads them.
pub fn wrong(key: &trigger::key::OriginKey) {
    drop(&key.secret);
}
