// expect: E0061 this function takes 4 arguments but 3 arguments were supplied
// design.md E5 and section 11: an engine is connected with the anchor a writer resumes a wall against; a connection with none is
// not a program.
pub async fn wrong(url: &str) -> Result<engine::walls::Walls, engine::refusal::Refusal> {
    engine::walls::Walls::connect(url, 4, loop {}).await
}
