// expect: E0616 field `secret`
// A key file's secret is private with no getter (ADR 0005 section 4; design.md E1): no code outside the `jowgik` command reads it,
// to print it, log it or send it; it signs inside the crate and is wiped when the key file is dropped.
pub fn wrong(key: &cli::key::KeyFile) -> &str {
    &key.secret
}
