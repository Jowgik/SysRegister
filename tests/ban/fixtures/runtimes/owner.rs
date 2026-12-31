// The one owner of the runtimes beside it: the check is told its path and must pass it. Never compiled.
fn owner() {
    let _made = tokio::runtime::Builder::new_multi_thread();
}
