// expect: E0599 no method named `declaring`
// A round that acts has no call to declare (JG064, held by the compiler).
pub fn wrong(content: engine::command::Content, declaration: engine::command::Declare) -> engine::command::Content {
    content.declaring(declaration)
}
