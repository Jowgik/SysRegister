// Planted runtimes made outside their one owner: each must be caught at its line. Never compiled; parsed only.
fn many() {
    let _made = tokio::runtime::Builder::new_multi_thread();
}
fn one() {
    let _made = Builder::new_current_thread();
}
fn whole() {
    let _made = tokio::runtime::Runtime::new();
}
#[tokio::main]
async fn main() {}
// Allowed beside them: a handle of the runtime that already runs, and a runtime made in test code.
fn held() {
    let _held = tokio::runtime::Handle::current();
}
#[cfg(test)]
mod tests {
    fn made() {
        let _made = tokio::runtime::Builder::new_current_thread();
    }
}
