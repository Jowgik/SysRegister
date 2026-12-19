// expect: compiles
// The one way to a key file outside the crate: its reader, from the file a key was written to.
pub fn right(file: &std::path::Path) -> Result<cli::key::KeyFile, contract::key_file::Refusal> {
    cli::key::KeyFile::read(file)
}
