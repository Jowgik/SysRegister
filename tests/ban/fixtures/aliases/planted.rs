// Planted for the ban 18 controls: each free `type` item below is an alias the check must name at its line.
type Plain = u64;
pub type Public<M> = Vec<M>;
pub(crate) type Crate<'a> = &'a str;
mod inner {
    type InsideAModule = (u8, u8);
}
fn holder() {
    type InsideAFunction = u32;
}
#[cfg(test)]
mod tests {
    type InTestCode = i64;
}
// Not aliases: a trait's associated type and an impl's.
trait Named {
    type Item;
}
struct Holder;
impl Named for Holder {
    type Item = u8;
}
